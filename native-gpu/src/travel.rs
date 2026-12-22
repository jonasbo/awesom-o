use super::*;
use motion::{mix, pulse, ramp, target, Pose};
use std::f32::consts::FRAC_PI_2;
use windows::Win32::Graphics::Gdi::*;
pub const FETCH: usize = 46;
pub const RETURN: usize = 47;

#[derive(Clone, Copy)]
struct Route {
    home: RECT,
    bounds: RECT,
    scale: f32,
    edge: f32,
    side: f32,
}
impl Route {
    fn new(home: RECT, bounds: RECT) -> Self {
        let scale = (home.right - home.left) as f32 / 452.;
        let x = (home.left + home.right) as f32 * 0.5;
        let left = (x - bounds.left as f32).max(0.);
        let right = (bounds.right as f32 - x).max(0.);
        Self {
            home,
            bounds,
            scale,
            edge: left.min(right),
            side: if right <= left { 1. } else { -1. },
        }
    }
    unsafe fn read(hwnd: HWND) -> Fallible<Self> {
        let mut r = RECT::default();
        GetWindowRect(hwnd, &mut r)?;
        let mut m = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let screen = MonitorFromPoint(
            POINT {
                x: (r.left + r.right) / 2,
                y: r.bottom - 32,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        GetMonitorInfoW(screen, &mut m).ok()?;
        Ok(Self::new(r, m.rcMonitor))
    }
    fn exit(self) -> f32 {
        self.side * (self.edge / self.scale + 120.) * 600. / 184.
    }
    fn pose(self, name: &str, t: f32, distance: f32, destination: usize) -> Pose {
        let mut p = target(0, 0.);
        let s = self.side;
        match name {
            "Fetch" => {
                let a = ramp(t, 0.19, 0.72);
                let run = ((t - 0.72) / 1.32).clamp(0., 1.);
                p.base = mix(p.base, s * FRAC_PI_2, a);
                p.body = mix(p.body, s * 1.36, ramp(t, 0.12, 0.65));
                p.head = mix(p.head, s * 1.22, ramp(t, 0.02, 0.47));
                p.drive = a;
                p.lean += s * 0.103 * pulse(t, 0.94, 0.24);
                p.nod += 12. * pulse(t, 0.62, 0.11);
                p.x = self.exit() * run * run;
            }
            "Return" => {
                let u = (t / 1.26).clamp(0., 1.);
                let dir = -s;
                p.x = distance * (1. - u).powi(2) + dir * 48. * pulse(t, 1.26, 0.19);
                p.base = mix(dir * FRAC_PI_2, p.base, ramp(t, 1.22, 1.87));
                p.body = mix(dir * 1.38, p.body, ramp(t, 1.16, 1.83));
                p.head = mix(dir * 1.22, p.head, ramp(t, 1.01, 1.68));
                p.lean = dir * (0.107 * pulse(t, 1.14, 0.17) - 0.044 * pulse(t, 1.38, 0.11));
                p.antenna = dir * 0.24 * ((t - 1.11) * 19.).sin() * pulse(t, 1.28, 0.25);
                p.bob = -13. * pulse(t, 1.23, 0.1);
                p.drive = 1. - ramp(t, 1.19, 1.78);
                if matches!(ACTIONS[destination].0, "Carrying" | "Package") {
                    p.paper = 1.
                }
            }
            "Peek" => {
                p = target(0, t);
                let hide = ramp(t, 0.08, 1.08) - ramp(t, 2.99, 4.);
                p.x = s * (self.edge / self.scale + 12.) * hide * 600. / 184.;
                p.head = s * (-0.39 - 0.35 * hide);
                p.tilt = -0.24 * hide * s;
                p.lean = -0.18 * hide * s;
                p.eye_x = -29. * hide * s;
                p.wink = pulse(t, 2.33, 0.12);
            }
            _ => {}
        }
        p
    }
    unsafe fn move_to(self, hwnd: HWND, x: f32) -> Fallible<(f32, f32)> {
        let offset = (x * self.scale * 184. / 600.).round() as i32;
        let left = self.home.left + offset;
        SetWindowPos(
            hwnd,
            None,
            left,
            self.home.top,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )?;
        Ok((
            (self.bounds.left - left) as f32 / self.scale,
            (self.bounds.right - left) as f32 / self.scale,
        ))
    }
}
#[derive(Default)]
pub struct Journey {
    route: Option<Route>,
    pub parked: bool,
    return_from: f32,
}
impl Journey {
    pub unsafe fn next(
        &mut self,
        hwnd: HWND,
        requested: usize,
        mode: usize,
        elapsed: f32,
    ) -> Fallible<Option<usize>> {
        if mode == 3 && (1.66..4.08).contains(&(elapsed % 4.72)) {
            return Ok(Some(mode));
        }
        // Keep the latest request queued until the turn is out of sight.
        if mode == FETCH && elapsed < 2.04 {
            return Ok(Some(FETCH));
        }
        if mode == FETCH && requested == FETCH {
            if !self.parked {
                self.parked = true;
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            return Ok(None);
        }
        if mode == RETURN && elapsed < 1.88 {
            return Ok(Some(RETURN));
        }
        if mode == FETCH {
            // return_from is the exact edge, independent of the last rendered frame.
            self.parked = false;
            return Ok(Some(RETURN));
        }
        let mut next = if requested == RETURN && mode != RETURN {
            FETCH
        } else {
            requested
        };
        if mode == RETURN && next == RETURN {
            MODE.store(0, Ordering::Relaxed);
            next = 0
        }
        if mode != next {
            if let Some(route) = self.route.take() {
                route.move_to(hwnd, 0.)?;
            }
            self.parked = false;
            if matches!(ACTIONS[next].0, "Fetch" | "Return" | "Peek") {
                let route = Route::read(hwnd)?;
                self.return_from = route.exit();
                self.route = Some(route);
            }
        }
        Ok(Some(next))
    }
    pub fn sample(&self, mode: usize, t: f32, destination: usize) -> Pose {
        if let Some(r) = self.route {
            r.pose(ACTIONS[mode].0, t, self.return_from, destination)
        } else {
            target(mode, t)
        }
    }
    pub unsafe fn position(
        &mut self,
        hwnd: HWND,
        f: &mut motion::Frame,
        destination: usize,
    ) -> Fallible<()> {
        if let Some(r) = self.route {
            if matches!(f.name, "Fetch" | "Return") {
                f.dust = Some((r.side, f.p.x, f.name == "Return"));
            }
            f.clip = Some(r.move_to(hwnd, f.p.x)?);
            f.p.x = 0.;
            if f.name == "Return" && ACTIONS[destination].0 == "Package" {
                f.name = "Package"
            }
        }
        Ok(())
    }
}
#[test]
fn travels_to_nearest_edge_and_returns() {
    let bounds = RECT {
        left: -1920,
        right: 0,
        top: 0,
        bottom: 1080,
    };
    for (x, expected) in [(-1790, -1.), (-960, 1.), (-140, 1.)] {
        let r = Route::new(
            RECT {
                left: x - 226,
                right: x + 226,
                top: 0,
                bottom: 288,
            },
            bounds,
        );
        assert_eq!(r.side, expected);
        let end = r.pose("Fetch", 2.05, 0., 0);
        assert!((end.x * 184. / 600. * expected - r.edge - 120.).abs() < 0.01);
        let start = r.pose("Return", 0., end.x, 13);
        assert_eq!(start.paper, 1.);
        assert_eq!(start.x, end.x);
        let home = r.pose("Return", 1.88, end.x, 0);
        assert!(home.x.abs() < 0.01);
        assert_eq!(home.drive, 0.);
    }
}
#[test]
fn queues_interruptions_until_safe_to_turn() {
    unsafe {
        // These decisions must leave the window untouched.
        let mut j = Journey::default();
        for t in [1.67, 2.4, 4.07, 7.2] {
            assert_eq!(j.next(HWND::default(), 1, 3, t).unwrap(), Some(3));
        }
        for side in [-1., 1.] {
            j.return_from = side * 1200.;
            for t in [0., 0.9, 1.9, 2.039] {
                assert_eq!(j.next(HWND::default(), 1, FETCH, t).unwrap(), Some(FETCH));
            }
            assert_eq!(
                j.next(HWND::default(), 2, FETCH, 2.05).unwrap(),
                Some(RETURN)
            );
            assert_eq!(j.return_from, side * 1200.);
            assert_eq!(
                j.next(HWND::default(), 1, RETURN, 1.87).unwrap(),
                Some(RETURN)
            );
        }
    }
}

#[test]
#[ignore = "Produces the numeric reference input for compare.cjs"]
fn export_trajectories() {
    let mut tracks = Vec::new();
    for (mode, side, limit) in [
        (3, 1., 9440),
        (FETCH, -1., 2040),
        (FETCH, 1., 2040),
        (RETURN, -1., 1880),
        (RETURN, 1., 1880),
    ] {
        let r = Route {
            home: RECT::default(),
            bounds: RECT::default(),
            edge: 248.,
            scale: 1.,
            side,
        };
        for clock in [&[8][..], &[16], &[13, 21, 32, 8, 19, 7]] {
            let mut rig = motion::Rig::default();
            let mut frames = Vec::new();
            let mut ms = 0;
            while ms <= limit {
                let t = ms as f32 / 1000.;
                let pose = if mode == 3 {
                    target(mode, t)
                } else {
                    r.pose(ACTIONS[mode].0, t, r.exit(), 13)
                };
                let f = rig.sample(mode, t, pose);
                let p = f.p;
                frames.push((
                    ms,
                    [
                        p.x,
                        p.z,
                        p.body,
                        p.head,
                        p.tilt,
                        p.nod,
                        p.antenna,
                        p.lean,
                        p.bob,
                        p.wave,
                        f.hop,
                        p.pump,
                        f.feet[0].x,
                        f.feet[0].up,
                        f.feet[1].x,
                        f.feet[1].up,
                    ],
                ));
                ms += clock[(frames.len() - 1) % clock.len()];
            }
            tracks.push((ACTIONS[mode].0, side, frames));
        }
    }
    std::fs::write("target/tracks.json", serde_json::to_vec(&tracks).unwrap()).unwrap();
}
