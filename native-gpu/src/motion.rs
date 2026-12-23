use std::f32::consts::{PI, TAU};
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let v = ((t - a) / (b - a)).clamp(0., 1.);
    v * v * (3. - 2. * v)
}
pub fn pulse(t: f32, c: f32, w: f32) -> f32 {
    (-((t - c) / w).powi(2)).exp()
}
fn wrap(v: f32) -> f32 {
    v.sin().atan2(v.cos())
}
macro_rules! pose{
 ($($key:ident),*)=>{
 #[derive(Default,Clone,Copy,Debug)]
 pub struct Pose{ $(pub $key:f32,)* }
 impl Pose{
 fn blend(self,b:Pose,t:f32)->Self{
 let mut p=Pose{$($key:mix(self.$key,b.$key,t),)*};
 p.head=self.head+wrap(b.head-self.head)*t;
 p.body=self.body+wrap(b.body-self.body)*t;
 p.base=self.base+wrap(b.base-self.base)*t;
 p
 }
 }
 }
}
pose!(
    x,
    z,
    base,
    body,
    head,
    tilt,
    nod,
    antenna,
    lean,
    eye_x,
    eye_y,
    open,
    focus,
    bob,
    phone,
    signal,
    speaking,
    keyboard,
    pump,
    haste,
    laptop,
    typing,
    left,
    right,
    chin,
    scratch,
    wave,
    wiggle,
    drive,
    smile,
    glint,
    lift,
    undo,
    sway,
    light,
    power,
    wink,
    asleep,
    shock,
    sad,
    squint,
    raise,
    salute,
    dangle,
    show,
    squeeze,
    applause,
    contact,
    inspect,
    twist,
    flap,
    scan,
    paper,
    math,
    point,
    fold,
    projection,
    dream,
    catch_sheet,
    file,
    grip,
    tx,
    ty,
    angle,
    binoculars,
    sip,
    building,
    build_time,
    news,
    balance,
    doodle,
    wipe,
    sweep,
    slip,
    cape,
    sign,
    grave,
    tap
);
#[derive(Copy, Clone)]
pub struct Tray {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub grip: f32,
    pub behind: bool,
}
impl Pose {
    pub fn tray(&self) -> Option<Tray> {
        let v = self.keyboard;
        if v <= 0. {
            return None;
        }
        let pull = ramp(v, 0.22, 0.52);
        let swing = ramp(v, 0.52, 0.9);
        Some(Tray {
            x: 280. * pull - 302. * swing,
            y: -262. + 61. * pull + 69. * swing - 15. * (PI * swing).sin()
                + 6. * pulse(v, 0.9, 0.027),
            angle: mix(-PI / 2., 0.064, ramp(v, 0.52, 0.84)) + 0.07 * pulse(v, 0.84, 0.042),
            grip: ramp(v, 0.08, 0.23) - ramp(v, 0.89, 1.),
            behind: v < 0.52,
        })
    }
    fn carry(&mut self) {
        let v = self.keyboard;
        if v <= 0. {
            return;
        }
        let glance = ramp(v, 0.04, 0.32) - ramp(v, 0.51, 0.86);
        let free = 1. - ramp(v, 0.02, 0.28);
        self.typing = ramp(v, 0.67, 0.95);
        self.chin *= free;
        self.wave *= free;
        self.head += 0.98 * glance;
        self.body += 0.35 * glance;
        self.tilt -= 0.18 * glance;
        self.eye_x = mix(self.eye_x, 38., glance);
        self.eye_y = mix(self.eye_y, 24., glance);
        self.nod += 7. * glance;
    }
}

const HOME: f32 = 0.095;
pub fn target(mode: usize, t: f32) -> Pose {
    let blink = pulse(t % 5.7, 2.52, 0.066).max(pulse(t % 11.4, 2.79, 0.05));
    let mut p = Pose {
        light: match mode {
            1 | 2 => 15.,
            3 => 16.,
            _ => 14.,
        },
        power: 0.94 + 0.06 * (3. * t).sin(),
        base: HOME,
        body: HOME,
        head: HOME + 0.035 * (t * 1.6).sin(),
        tilt: -0.037 + 0.018 * (2. * t).sin(),
        nod: 2.5 * (2.4 * t).sin(),
        antenna: 0.035 * (3. * t).sin(),
        eye_x: 7. * (1.5 * t).sin(),
        open: 1. - 0.97 * blink,
        bob: 1.6 * (2.4 * t).sin(),
        ..Default::default()
    };
    match mode {
        1 => {
            let u = t % 3.3;
            let typing = 1. - ramp(u, 2.4, 2.55) + ramp(u, 3., 3.3);
            let beat = 25. * t + 1.3 * (6. * t).sin();
            p.typing = 1.;
            p.keyboard = 1.;
            p.head = -0.22 + 0.04 * (3. * t).sin();
            p.tilt = 0.025 + 0.02 * (beat * 0.5).sin();
            p.nod = 13. * typing + 2. * (beat * 2.).cos();
            p.eye_y = 35. * typing;
            p.eye_x = 16. * (4. * t).sin();
            p.open *= 0.74;
            p.left = typing * beat.sin().max(0.).powi(2);
            p.right = typing * (-beat.sin()).max(0.).powi(2);
            let m = t % 13.2;
            p.undo = ramp(m, 8.85, 9.12) - ramp(m, 10.05, 10.3);
            p.shock = pulse(m, 8.96, 0.21);
            p.tilt += p.undo * 0.13;
            p.right = mix(p.right, (46. * t).sin().max(0.).powi(2), p.undo);
            p.left *= 1. - p.undo;
            p.eye_x = mix(p.eye_x, 36., p.undo);
            p.eye_y += 7. * p.undo;
        }
        2 => {
            let u = t % 5.4;
            let glance = ramp(u, 1.43, 1.61) - ramp(u, 3.45, 3.63);
            let ponder = ramp(u, 1.61, 2.2) - ramp(u, 3.62, 4.34);
            let tap = pulse(u, 0.72, 0.13) + pulse(u, 1.07, 0.12) + pulse(u, 3.19, 0.15);
            p.chin = 1.;
            p.head = -0.43 + 0.58 * ponder;
            p.tilt = 0.29 - 0.45 * ponder + 0.027 * tap;
            p.nod = -8. + 6. * -ponder + 4. * tap;
            p.eye_x = -28. + 60. * glance;
            p.eye_y = -26. - 9. * ponder + 8. * tap;
            p.scratch = tap;
            p.focus = 0.42 + 0.45 * ponder;
            p.open *= 1. - 0.45 * pulse(u, 4.52, 0.23);
            p.antenna = 0.09 * (4. * t).sin() + 0.09 * tap;
        }
        3 => {
            let u = t % 4.72;
            let beat = (u / 0.34) as usize;
            let v = u % 0.34 / 0.34;
            let eager = 1. - ramp(u, 1.04, 1.36) + ramp(u, 4.32, 4.72);
            if beat < 3 {
                let f = ((v - 0.22) / 0.78).clamp(0., 1.);
                p.lift = 4. * f * (1. - f) * [72., 101., 83.][beat];
                p.bob = -21. * pulse(v, 0.13, 0.105) + 6. * (f * PI).sin();
                p.lean = 0.0011 * p.lift * if beat == 1 { -1. } else { 1. };
                p.antenna = 0.33 * (v * TAU).sin();
            }
            p.bob -= 15. * pulse(u, 1.064, 0.06);
            let turn = ramp(u, 1.23, 1.81) - ramp(u, 3.94, 4.55);
            let q = TAU * ramp(u, 1.66, 4.08);
            p.x = -440. * q.sin();
            p.z = 440. * (q.cos() - 1.);
            p.base = HOME + (-PI / 2. - HOME) * turn - q;
            let frenzy = eager * (1. - ramp(u, 1., 1.34));
            p.body = p.base + 0.16 * q.sin();
            p.head = p.base - 0.3 * (q / 2.).sin() + 0.18 * frenzy * (15. * u).sin();
            p.drive = turn;
            p.wave = eager;
            p.wiggle = frenzy * (23. * u).sin();
            p.tilt = 0.075 + 0.14 * frenzy * (16. * u).sin() + 0.13 * (q / 2.).sin();
            p.eye_y = -12. * eager;
            p.open = eager * 1.13 + (1. - eager) * p.open;
            p.glint = eager;
            p.smile = ramp(u, 0.96, 1.08) - ramp(u, 1.32, 1.53);
        }
        0 => {}
        _ => crate::reactions::pose(&mut p, crate::ACTIONS[mode].0, t),
    }
    p
}
#[derive(Default, Clone, Copy)]
struct Spring {
    value: f32,
    speed: f32,
}
impl Spring {
    fn follow(&mut self, goal: f32, dt: f32, f: f32, d: f32, angle: bool) -> f32 {
        if dt <= 0. || dt > 0.12 {
            self.value = goal;
            self.speed = 0.;
            return goal;
        }
        let n = (dt * 180.).ceil() as i32;
        let step = dt / n as f32;
        for _ in 0..n {
            let err = goal - self.value;
            self.speed +=
                (f * f * if angle { wrap(err) } else { err } - 2. * d * f * self.speed) * step;
            self.value += self.speed * step;
        }
        self.value
    }
}
#[derive(Default)]
pub struct Rig {
    previous: Option<Pose>,
    source: Option<Pose>,
    last: f32,
    mode: usize,
    joints: [Spring; 8],
    speed: f32,
    velocity: f32,
    phase: f32,
    amount: f32,
    forward: f32,
}
#[derive(Default, Copy, Clone)]
pub struct Foot {
    pub x: f32,
    pub z: f32,
    pub up: f32,
    pub angle: f32,
    pub sign: f32,
}
pub struct Frame {
    pub badge: &'static str,
    pub outfit: &'static str,
    /// The used part of an agent limit, from 0 to 1.
    pub gauge: f32,
    pub lamps: [bool; 3],
    pub dust: Option<(f32, f32, bool)>,
    pub clip: Option<(f32, f32)>,
    pub name: &'static str,
    pub time: f32,
    pub p: Pose,
    pub feet: [Foot; 2],
    pub hop: f32,
    pub step: Option<bool>,
    pub contact_hit: bool,
}
impl Rig {
    pub fn delay(&self, mode: usize) -> f32 {
        if mode == 1 {
            return 1.32;
        }
        let stow = 1.12 * self.previous.map_or(0., |p| p.keyboard);
        if self.previous.is_none() || mode == crate::travel::RETURN {
            0.
        } else if mode == crate::travel::FETCH {
            stow
        } else {
            0.56 + stow * 0.75
        }
    }
    pub fn sample(&mut self, mode: usize, time: f32, mut target: Pose) -> Frame {
        let mut dt = time - self.last;
        if self.mode != mode || self.previous.is_none() {
            self.mode = mode;
            self.source = if mode == crate::travel::RETURN {
                None
            } else {
                self.previous
            };
            dt = if self.source.is_none() { 0. } else { 1. / 60. };
        }
        self.last = time;
        if let Some(from) = self.source {
            let typing = mode == 1;
            let fetch = mode == crate::travel::FETCH;
            let stow = 1.12 * from.keyboard;

            let delay = if typing || fetch { 0. } else { stow * 0.75 };
            let duration = if typing {
                1.32
            } else if fetch {
                if stow > 0. {
                    stow
                } else {
                    2.04
                }
            } else {
                delay + 0.56
            };
            let to = target;
            target = from.blend(to, ramp(time, delay, duration));
            if fetch && stow == 0. {
                // The departure already contains a staggered turn from neutral.
                target = from.blend(to, ramp(time, 0., 0.49));
                let turn = |angle: f32, start: f32, end: f32, yaw: f32| {
                    let u = ramp(time, start, end);
                    if u == 0. {
                        return angle;
                    }
                    let side = (to.head - HOME).signum();
                    let goal = side * yaw;
                    angle + wrap(goal - angle) * u
                };
                target.base = turn(from.base, 0.19, 0.72, PI / 2.);
                target.body = turn(from.body, 0.12, 0.65, 1.36);
                target.head = turn(from.head, 0.02, 0.47, 1.22);
                target.drive = mix(from.drive, 1., to.drive);
                target.x = to.x + from.x * (1. - ((time - 0.72) / 1.32).clamp(0., 1.).powi(2));
            } else if time < duration {
                target.keyboard = if typing {
                    mix(from.keyboard, 1., time / duration)
                } else {
                    (from.keyboard - time / 1.12).max(0.)
                };
                if !fetch {
                    let hand = ramp(time, delay + 0.07, duration - 0.03);
                    target.chin = mix(from.chin, to.chin, hand);
                    target.typing = mix(from.typing, to.typing, hand);
                    target.eye_x = mix(from.eye_x, to.eye_x, ramp(time, delay, delay + 0.24));
                    target.eye_y = mix(from.eye_y, to.eye_y, ramp(time, delay, delay + 0.28));
                    target.open *= 1. - 0.88 * pulse(time, delay + 0.18, 0.06);
                    target.nod += 10. * pulse(time, delay + 0.23, 0.12);
                    target.antenna += 0.14 * (14. * time).sin() * (1. - time / duration);
                }
            }
            if time >= duration {
                self.source = None
            }
        }
        let prev = self.previous.unwrap_or(target);
        self.previous = Some(target);
        let mut p = target;
        p.light = crate::reactions::light(crate::ACTIONS[mode].0);
        let dx = p.x - prev.x;
        let dz = p.z - prev.z;
        let travel = dx.hypot(dz).hypot(74. * wrap(p.base - prev.base));
        let reset = dt <= 0. || dt > 0.2;
        if reset {
            self.speed = 0.;
            self.amount = 0.;
            self.forward = 1.;
        }
        let speed = if reset { 0. } else { travel / dt.max(0.001) };
        self.speed = mix(self.speed, speed, 1. - (-dt * 18.).exp());
        let run = ramp(self.speed, 370., 880.);
        let length = 75. + 47. * run + 34. * ramp(self.speed, 1030., 1650.);
        let old_phase = self.phase;
        self.phase = (self.phase + dt * (speed / length).min(10.)) % 2.;
        self.amount = mix(
            self.amount,
            ramp(self.speed, 8., 157.),
            1. - (-dt * 28.).exp(),
        );
        let moving = self.amount * (1. - ramp(p.lift, 0., 14.));
        let (s, c) = p.base.sin_cos();
        if !reset && travel > 0.01 {
            self.forward = mix(
                self.forward,
                (s * dx + c * dz) / travel,
                1. - (-dt * 30.).exp(),
            )
        }
        let mut feet = [-1., 1.].map(|sign| {
            let u = (self.phase + if sign > 0. { 1. } else { 0. }) % 2.;
            let swing = if u > 1. { (PI * (u - 1.)).sin() } else { 0. };
            let reach = if u < 1. {
                0.5 - u
            } else {
                ramp(u, 1., 2.) - 0.5
            };
            let z = reach * length * self.forward * moving + sign * 7.;
            Foot {
                x: sign * 86. * c + z * s,
                z: z * c - sign * 86. * s,
                up: swing * moving * (19. + 13. * run),
                angle: swing * (u * PI).cos() * 0.57 * moving * s * self.forward,
                sign,
            }
        });
        if feet[0].z > feet[1].z {
            feet.swap(0, 1)
        }
        let beat = (PI * self.phase).sin();
        let shift = beat * moving;
        let bounce = beat * shift;
        p.body += 0.075 * shift;
        p.tilt -= 0.043 * shift;
        p.nod += 3. * shift;
        p.lean += 0.043 * shift * c;
        p.antenna += 0.15 * shift - 0.07 * bounce;
        p.pump = (PI * self.phase - 0.25).cos() * moving * self.forward;
        p.haste = run;
        p.carry();
        let j = &mut self.joints;
        if prev.lift > 0. && p.lift == 0. {
            j[0].speed -= 410.
        }
        p.bob = j[0].follow(p.bob, dt, 34., 0.5, false);
        let tilt = j[1].follow(p.tilt, dt, 29., 0.68, false);
        let acceleration = if dt > 0. && dt <= 0.12 {
            let v = dx / dt;
            let a = (v - self.velocity) / dt;
            self.velocity = v;
            a
        } else {
            self.velocity = 0.;
            0.
        };
        let lean = j[2].follow(
            p.lean - (acceleration * 0.000017).clamp(-0.065, 0.065),
            dt,
            22.,
            0.57,
            false,
        );
        p.nod = j[3].follow(p.nod + 0.45 * p.bob, dt, 27., 0.56, false);
        p.head = j[4].follow(p.head, dt, 25., 0.76, true);
        let lag = ((p.tilt - tilt) * 1.6 + p.lean - lean).clamp(-0.34, 0.34);
        p.antenna = j[5].follow(p.antenna - lag + 0.009 * p.bob, dt, 23., 0.29, false);
        p.sway = j[6].follow(-120. * lean + 1.1 * p.bob, dt, 20., 0.54, false);
        p.wave = j[7].follow(p.wave, dt, 29., 0.7, false);
        p.tilt = tilt;
        p.lean = lean;
        Frame {
            badge: "",
            outfit: "",
            gauge: 0.,
            lamps: [false; 3],
            dust: None,
            clip: None,
            name: crate::ACTIONS[mode].0,
            time,
            p,
            feet,
            step: (moving > 0.45 && old_phase.floor() != self.phase.floor())
                .then_some(self.phase >= 1.),
            contact_hit: p.contact > 0.92 && prev.contact <= 0.92,
            hop: bounce * (7. + run * 10.),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_stows_and_reverses_without_jumping() {
        for cut in [0.19, 0.42, 0.67, 0.93, 1.15, 1.32] {
            let mut rig = Rig::default();
            rig.sample(0, 0., target(0, 0.));
            assert_eq!(rig.delay(1), 1.32);
            let mut yaw = target(0, 0.).head;
            for step in 0..=132 {
                let t = step as f32 / 100.;
                if t > cut {
                    break;
                }
                let p = rig.sample(1, t, target(1, 0.)).p;
                assert!((p.keyboard - t / 1.32).abs() < 0.0001);
                assert!(wrap(p.head - yaw).abs() < 0.08);
                yaw = p.head;
                if let Some(tray) = p.tray() {
                    assert_eq!(tray.behind, p.keyboard < 0.52);
                    if (p.keyboard - 0.52).abs() < 0.01 {
                        assert!(tray.x > 275.)
                    }
                }
            }
            let start = rig.previous.unwrap().keyboard;
            let delay = rig.delay(2);
            for step in 0..=160 {
                let t = step as f32 / 100.;
                let p = rig.sample(2, t, target(2, (t - delay).max(0.))).p;
                assert!((p.keyboard - (start - t / 1.12).max(0.)).abs() < 0.0001);
                assert!(
                    wrap(p.head - yaw).abs() < 0.1,
                    "head jump at {t} after {cut}"
                );
                yaw = p.head;
                if t > delay {
                    assert!(p.tray().is_none())
                }
            }
        }
    }
    #[test]
    fn matches_original_pose_targets() {
        let rows: Vec<Vec<f32>> =
            serde_json::from_slice(include_bytes!("../assets/reference.json")).unwrap();
        assert_eq!(rows.len(), 532);
        for row in rows {
            let mode = row[0] as usize;
            let t = row[1];
            let p = target(mode, t);
            let values = [
                p.x, p.z, p.head, p.tilt, p.nod, p.eye_x, p.eye_y, p.open, p.lift, p.left, p.right,
                p.chin, p.wave, p.antenna, p.body,
            ];
            for (i, (a, b)) in values.into_iter().zip(&row[2..]).enumerate() {
                let diff = if i == 2 || i == 14 {
                    wrap(a - b)
                } else {
                    a - b
                };
                assert!(
                    diff.abs() < 0.003,
                    "mode {mode}, t {t}, component {i}, got {a} expected {b}"
                );
            }
        }
    }
    #[test]
    fn head_motion_continuous_across_cycles_and_actions() {
        let mut rig = Rig::default();
        let mut prev = None;
        for mode in [0, 1, 2, 3, 2, 1, 0] {
            for tick in 0..900 {
                let t = tick as f32 / 60.;
                let f = rig.sample(mode, t, target(mode, t));
                if let Some(yaw) = prev {
                    let delta = wrap(f.p.head - yaw).abs().to_degrees();
                    assert!(delta < 6., "{mode} {t} head jump {delta}");
                }
                prev = Some(f.p.head);
                assert!(f.feet[0].z <= f.feet[1].z);
            }
        }
    }
}
