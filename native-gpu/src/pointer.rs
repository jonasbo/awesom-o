use super::*;
use motion::{pulse, ramp, target, Pose};
use std::cell::RefCell;
use windows::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::*};
#[derive(Clone, Copy)]
struct Press {
    point: POINT,
    origin: RECT,
    double: bool,
    lift: Option<Instant>,
}
#[derive(Default)]
struct Pointer {
    press: Option<Press>,
    landed: Option<Instant>,
    touched: bool,
    travel: bool,
}
thread_local! {static POINTER:RefCell<Pointer>=RefCell::new(Pointer::default());}
pub fn travel(active: bool) {
    POINTER.with_borrow_mut(|s| s.travel = active)
}
pub fn touch() {
    POINTER.with_borrow_mut(|s| s.touched = true)
}
pub fn take_touch() -> bool {
    POINTER.with_borrow_mut(|s| std::mem::take(&mut s.touched))
}
pub fn held() -> bool {
    POINTER.with_borrow(|s| s.press.is_some())
}
pub fn moving() -> bool {
    POINTER.with_borrow(|s| {
        s.press.is_some_and(|p| p.lift.is_some())
            || s.landed.is_some_and(|x| x.elapsed().as_secs_f32() < 1.1)
    })
}
pub fn pose(p: &mut Pose) {
    POINTER.with_borrow(|s| {
        if let Some(at) = s.press.and_then(|p| p.lift) {
            let t = at.elapsed().as_secs_f32();
            *p = target(0, 0.);
            p.shock = 1.;
            p.dangle = 1.;
            p.flap = (18. * t).sin();
            p.tilt = 0.15 * (7. * t).sin();
            p.eye_y = 25.;
        } else if let Some(at) = s.landed {
            let t = at.elapsed().as_secs_f32();
            if t < 1.1 {
                p.bob = -23. * pulse(t, 0.08, 0.08);
                p.squint = 1. - ramp(t, 0.55, 1.08);
                p.tilt = -0.19 * (1. - ramp(t, 0.5, 0.95))
            }
        }
    })
}
fn click(action: &str, double: bool) -> Option<usize> {
    let name = match action {
        "Sleep" => "Wake",
        "Waiting" | "Warning" | "Attention" | "Knock" | "Sign" => "Idle",
        _ if double => "Salute",
        _ => return None,
    };
    reactions::index(name)
}
fn clamp(rect: RECT, area: RECT) -> (i32, i32) {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let foot = 264 * h / 288;
    let x = (rect.left + w / 2).clamp(area.left + 84, (area.right - 84).max(area.left + 84));
    let y = (rect.top + foot).clamp(area.top + 232, (area.bottom - 12).max(area.top + 232));
    (x - w / 2, y - foot)
}
unsafe fn finish(hwnd: HWND, cancelled: bool) {
    let Some(p) = POINTER.with_borrow_mut(|s| s.press.take()) else {
        return;
    };
    if !cancelled {
        let _ = ReleaseCapture();
    }
    if p.lift.is_some() {
        let mut rect = RECT::default();
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetWindowRect(hwnd, &mut rect).is_ok()
            && GetMonitorInfoW(MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST), &mut info)
                .as_bool()
        {
            let (x, y) = clamp(rect, info.rcWork);
            let _ = SetWindowPos(
                hwnd,
                None,
                x,
                y,
                0,
                0,
                SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            desktop::save_position(hwnd);
        }
        POINTER.with_borrow_mut(|s| s.landed = Some(Instant::now()));
        crate::audio::play("Land");
    } else if !cancelled && !panel::focus_waiting() {
        let action = ACTIONS[MODE.load(Ordering::Relaxed) % ACTIONS.len()].0;
        if action != "Sleep" {
            companion::request(companion::Request::Poke)
        }
        if p.double && action != "Sleep" {
            let _ = ask::open(hwnd);
        }
        if let Some(next) = click(action, p.double) {
            MODE.store(next, Ordering::Relaxed)
        }
    }
}
pub unsafe fn handle(hwnd: HWND, msg: u32, l: LPARAM) -> bool {
    match msg {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_MOUSEMOVE => {
            if msg == WM_MOUSEMOVE && !held() {
                return false;
            }
            if POINTER.with_borrow(|s| s.travel) {
                return false;
            }
            let mut pt = POINT {
                x: l.0 as i16 as i32,
                y: (l.0 >> 16) as i16 as i32,
            };
            if !ClientToScreen(hwnd, &mut pt).as_bool() {
                return false;
            }
            if msg != WM_MOUSEMOVE {
                let mut origin = RECT::default();
                if GetWindowRect(hwnd, &mut origin).is_err() {
                    return false;
                }
                let _ = SetCapture(hwnd);
                POINTER.with_borrow_mut(|s| {
                    s.touched = true;
                    s.press = Some(Press {
                        point: pt,
                        origin,
                        double: msg == WM_LBUTTONDBLCLK,
                        lift: None,
                    })
                });
            } else if let Some(p) = POINTER.with_borrow(|s| s.press) {
                let dx = pt.x - p.point.x;
                let dy = pt.y - p.point.y;
                if p.lift.is_some() || dx.abs() + dy.abs() >= 5 {
                    POINTER.with_borrow_mut(|s| {
                        if let Some(press) = &mut s.press {
                            press.lift.get_or_insert_with(Instant::now);
                        }
                    });
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        p.origin.left + dx,
                        p.origin.top + dy,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            true
        }
        WM_LBUTTONUP => {
            finish(hwnd, false);
            true
        }
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            finish(hwnd, true);
            false
        }
        _ => false,
    }
}
#[test]
fn click_and_drop() {
    assert_eq!(click("Idle", false), None);
    assert_eq!(click("Waiting", false), Some(0));
    assert_eq!(click("Sleep", false), reactions::index("Wake"));
    assert_eq!(click("Idle", true), reactions::index("Salute"));
    let area = RECT {
        left: -1920,
        top: 0,
        right: 0,
        bottom: 1040,
    };
    let r = RECT {
        left: -2600,
        top: -600,
        right: -2148,
        bottom: -312,
    };
    let (x, y) = clamp(r, area);
    assert_eq!((x + 226, y + 264), (-1836, 232));
}

// Exercise the companion's own handlers without moving the system cursor or
// synthesizing any input in other applications.
pub unsafe fn smoke(hwnd: HWND) -> Fallible<()> {
    let mut home = RECT::default();
    GetWindowRect(hwnd, &mut home)?;
    let shape = CreateRectRgn(0, 0, 0, 0);
    let _ = GetWindowRgn(hwnd, shape);
    let center = PtInRegion(
        shape,
        (home.right - home.left) / 2,
        (home.bottom - home.top) * 2 / 3,
    )
    .as_bool();
    let corner = PtInRegion(shape, 2, 2).as_bool();
    let _ = DeleteObject(shape);
    if corner || !center {
        return Err("Unexpected window hit region".into());
    }
    let point = |x: i32, y: i32| LPARAM(((y << 16) | x) as isize);
    let down = point(180, 140);
    handle(hwnd, WM_LBUTTONDOWN, down);
    handle(hwnd, WM_MOUSEMOVE, point(181, 141));
    if moving() {
        return Err("Pointer jitter triggered a drag".into());
    }
    handle(hwnd, WM_MOUSEMOVE, point(156, 119));
    let mut current = RECT::default();
    GetWindowRect(hwnd, &mut current)?;
    if !moving() || current.left != home.left - 24 || current.top != home.top - 21 {
        return Err("Drag location mismatch".into());
    }
    handle(hwnd, WM_LBUTTONUP, down);
    if held() {
        return Err("Capture was not released".into());
    }
    MODE.store(reactions::index("Sleep").unwrap(), Ordering::Relaxed);
    handle(hwnd, WM_LBUTTONDOWN, down);
    handle(hwnd, WM_LBUTTONUP, down);
    if MODE.load(Ordering::Relaxed) != reactions::index("Wake").unwrap() {
        return Err("Sleeping robot did not wake".into());
    }
    MODE.store(0, Ordering::Relaxed);
    Ok(())
}
