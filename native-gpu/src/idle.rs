use super::*;
use motion::{mix, ramp, Pose};
use std::f32::consts::TAU;
pub const GESTURES: [&str; 7] = [
    "Look around",
    "Wink",
    "Polish visor",
    "Check feet",
    "Rock and roll",
    "Read paper",
    "Doodle",
];
static QUEUED: AtomicUsize = AtomicUsize::new(usize::MAX);
pub fn request(id: usize) {
    QUEUED.store(id, Ordering::Relaxed);
    MODE.store(0, Ordering::Relaxed)
}
pub struct Idle {
    since: Instant,
    deadline: Instant,
    seed: u64,
    bag: Vec<usize>,
    last: usize,
    cue: Option<(usize, Instant, f32)>,
    mouse: Option<POINT>,
    eyes: Option<(Instant, f32, f32)>,
    x: f32,
    y: f32,
    quiet: bool,
    active: bool,
}
impl Idle {
    pub fn new() -> Self {
        let now = Instant::now();
        let mut idle = Self {
            since: now,
            deadline: now,
            seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
                | 1,
            bag: Vec::new(),
            last: usize::MAX,
            cue: None,
            mouse: None,
            eyes: None,
            x: 0.,
            y: 0.,
            quiet: desktop::quiet(),
            active: false,
        };
        idle.delay();
        idle
    }
    fn random(&mut self) -> f32 {
        let mut bits = self.seed;
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        self.seed = bits;
        (bits >> 40) as f32 / 16777216.
    }
    fn delay(&mut self) {
        let delay = (15. + 25. * self.random()) * if self.quiet { 4. } else { 1. };
        self.deadline = Instant::now() + Duration::from_secs_f32(delay)
    }
    fn pick(&mut self) -> usize {
        if self.bag.is_empty() {
            self.bag.extend(0..GESTURES.len())
        }
        let mut i = (self.random() * self.bag.len() as f32) as usize;
        if self.bag[i] == self.last && self.bag.len() > 1 {
            i = (i + 1) % self.bag.len()
        }
        self.bag.swap_remove(i)
    }
    pub fn timeout(&mut self, requested: usize, busy: bool) -> usize {
        let touched = pointer::take_touch();
        if touched || busy || pointer::held() || !matches!(ACTIONS[requested].0, "Idle" | "Sleep") {
            self.since = Instant::now();
            return requested;
        }
        let (sleep, hide) = desktop::timeouts();
        let age = self.since.elapsed().as_secs() / 60;
        if hide > 0 && age >= hide {
            desktop::auto_hide();
            return travel::FETCH;
        }
        if sleep > 0 && age >= sleep && requested == 0 {
            let id = reactions::index("Sleep").unwrap();
            MODE.store(id, Ordering::Relaxed);
            return id;
        }
        requested
    }
    pub unsafe fn update(&mut self, hwnd: HWND, mode: usize, t: f32) -> u32 {
        let now = Instant::now();
        if self.quiet != desktop::quiet() {
            self.quiet = desktop::quiet();
            self.delay()
        }
        if mode != 0 || pointer::moving() {
            if self.active {
                self.active = false;
                self.cue = None;
                self.delay();
                self.x = 0.;
                self.y = 0.;
                self.eyes = None;
            }
            if pointer::moving() || t < 1.6 {
                return 60;
            }
            return ACTIONS[mode].1;
        }
        self.active = true;
        let mut pt = POINT::default();
        let mut r = RECT::default();
        if GetCursorPos(&mut pt).is_ok()
            && self.mouse != Some(pt)
            && GetWindowRect(hwnd, &mut r).is_ok()
        {
            self.mouse = Some(pt);
            let k = (r.right - r.left) as f32 / 452. * 184. / 600.;
            let x = (pt.x - (r.left + r.right) / 2) as f32;
            let y = (pt.y - r.top) as f32 - 264. * k * 600. / 184.;
            if k > 0. && x.abs() < 520. && y.abs() < 540. {
                self.eyes = Some((now, (x / (330. * k)).tanh(), ((y / k + 410.) / 225.).tanh()))
            }
        }
        if self
            .cue
            .is_some_and(|(_, start, rate)| start.elapsed().as_secs_f32() * rate >= 3.3)
        {
            self.cue = None;
            self.delay()
        }
        if t > 0.5 {
            let q = QUEUED.swap(usize::MAX, Ordering::Relaxed);
            if q < GESTURES.len() || self.cue.is_none() && now >= self.deadline {
                self.last = if q < GESTURES.len() { q } else { self.pick() };
                self.cue = Some((self.last, now, 0.92 + 0.16 * self.random()))
            }
        }
        if self.cue.is_some() || t < 0.5 {
            60
        } else {
            30
        }
    }
    pub fn apply(&mut self, p: &mut Pose, t: f32) {
        if let Some((id, start, rate)) = self.cue {
            gesture(p, id, start.elapsed().as_secs_f32() * rate);
            return;
        }
        let (dx, dy) = self
            .eyes
            .filter(|(at, _, _)| at.elapsed().as_millis() < 4800)
            .map(|(_, x, y)| (x, y))
            .unwrap_or_default();
        self.x = mix(self.x, dx, 0.19);
        self.y = mix(self.y, dy, 0.19);
        let a = ramp(t, 0.42, 0.67);
        p.eye_x += 32. * self.x * a;
        p.eye_y += 29. * self.y * a;
        p.head += 0.64 * self.x * a;
        p.nod += 9. * self.y * a;
        p.tilt += 0.08 * self.x * a;
    }
}
pub fn gesture(p: &mut Pose, id: usize, t: f32) {
    let hold = |a, b, c, d| ramp(t, a, b) - ramp(t, c, d);
    let active = hold(0., 0.64, 2.52, 3.26);
    match GESTURES[id] {
        "Read paper" => {
            p.paper = active;
            p.news = active;
            p.eye_y = 35. * active;
            p.eye_x = 27. * (7. * t).sin() * active;
            p.nod += 12. * active;
            p.tilt -= 0.13 * active
        }
        "Doodle" => {
            p.doodle = hold(0.34, 1.93, 2.63, 3.21);
            p.head += 0.34 * active;
            p.glint = hold(2.18, 2.45, 2.98, 3.26)
        }
        "Look around" => {
            let glance = hold(0.02, 0.15, 1.14, 1.28) - hold(1.14, 1.28, 2.46, 2.65);
            let turn = hold(0.18, 0.69, 1.28, 1.86) - hold(1.28, 1.86, 2.62, 3.22);
            p.eye_x += 29. * glance;
            p.head += 0.84 * turn;
            p.body += 0.25 * turn;
            p.tilt -= 0.16 * turn;
            p.focus = active * 0.72;
            p.squint = hold(1.86, 2.06, 2.32, 2.53)
        }
        "Wink" => {
            p.head += active * 0.38;
            p.tilt -= 0.24 * active;
            p.wink = hold(0.66, 0.8, 1.1, 1.28);
            p.nod += 9. * p.wink;
            p.smile = hold(1.29, 1.59, 2.32, 2.67)
        }
        "Polish visor" => {
            p.wipe = hold(0.19, 0.88, 2.25, 2.94);
            p.sweep = (TAU * 2. * ((t - 0.88) / 1.37).clamp(0., 1.)).cos();
            p.eye_x += 26. * active;
            p.tilt -= 0.12 * active;
            p.head += 0.26 * active;
            p.open *= 1. - 0.92 * hold(0.7, 0.88, 2.24, 2.45);
            p.glint = hold(2.48, 2.67, 2.95, 3.23)
        }
        "Check feet" => {
            p.eye_x += 32. * hold(0., 0.19, 2.3, 2.6);
            p.eye_y += 37. * hold(0., 0.2, 2.56, 2.8);
            p.head += 0.67 * active;
            p.tilt += 0.24 * active;
            p.nod += 21. * active;
            p.lean += 0.072 * active;
            p.squint = hold(0.68, 0.86, 2.21, 2.59);
            p.base -= 0.36 * (7. * t).sin() * hold(0.7, 1., 2.1, 2.5)
        }
        "Rock and roll" => {
            let roll = (t * 4.5).sin() * active;
            p.base -= 0.47 * active;
            p.x += 64. * roll;
            p.lean -= 0.082 * roll;
            p.smile = active;
            p.tilt += 0.09 * roll
        }
        _ => {}
    }
}
#[test]
fn shuffled_bags() {
    let mut idle = Idle::new();
    for _ in 0..50 {
        let mut used = std::collections::HashSet::new();
        for _ in 0..GESTURES.len() {
            let next = idle.pick();
            assert_ne!(idle.last, next);
            idle.last = next;
            assert!(used.insert(next));
        }
    }
}
#[test]
fn sleep_and_hide_share_time_and_interaction_resets_them() {
    let mut idle = Idle::new();
    unsafe {
        desktop::command(HWND::default(), 3001).unwrap();
        desktop::command(HWND::default(), 5005).unwrap();
    }
    let sleep = reactions::index("Sleep").unwrap();
    assert_eq!(idle.timeout(0, false), 0);
    idle.since = Instant::now() - Duration::from_secs(61);
    assert_eq!(idle.timeout(0, false), sleep);
    idle.since = Instant::now() - Duration::from_secs(301);
    assert_eq!(idle.timeout(sleep, false), travel::FETCH);
    assert!(desktop::hidden());
    desktop::wake();
    assert_eq!(idle.timeout(0, false), 0);
    assert!(!desktop::hidden());
    idle.since = Instant::now() - Duration::from_secs(301);
    assert_eq!(idle.timeout(0, true), 0);
    assert_eq!(idle.timeout(0, false), 0);
    MODE.store(0, Ordering::Relaxed);
}
