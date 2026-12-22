use super::*;
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, fs, path::PathBuf};
use windows::Win32::{Graphics::Gdi::*, UI::Shell::*};
#[path = "settings.rs"]
pub mod settings;
const CALLBACK: u32 = WM_APP + 10;
#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "PascalCase")]
struct Preferences {
    check_health: bool,
    check_seconds: u32,
    endpoints: Vec<String>,
    size: i32,
    receive_mail: bool,
    meeting_minutes: u32,
    sources: Vec<String>,
    sound: bool,
    alerts: bool,
    celebrate: bool,
    follow: bool,
    on_top: bool,
    quiet: bool,
    sleep_minutes: u64,
    hide_minutes: u64,
    position: Option<(i32, i32)>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            check_health: false,
            check_seconds: 60,
            endpoints: vec![],
            size: 184,
            receive_mail: true,
            meeting_minutes: 5,
            sources: vec![],
            sound: false,
            alerts: true,
            celebrate: true,
            follow: false,
            on_top: true,
            quiet: false,
            sleep_minutes: 0,
            hide_minutes: 15,
            position: None,
        }
    }
}
fn folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Awesomo3000"))
}
impl Preferences {
    fn load() -> Self {
        let Some(dir) = folder() else {
            return Self::default();
        };
        let read =
            |file: &str| serde_json::from_slice::<Self>(&fs::read(dir.join(file)).ok()?).ok();
        let mut p = read("rust-preview.json").unwrap_or_else(|| {
            let mut p = read("preferences.json").unwrap_or_default();
            p.check_health = false;
            if let Ok(data) = fs::read_to_string(dir.join("position.txt")) {
                let mut lines = data
                    .trim_start_matches('\u{feff}')
                    .lines()
                    .filter_map(|s| s.parse().ok());
                p.position = lines.next().zip(lines.next());
            }
            p
        });
        p.meeting_minutes = p.meeting_minutes.min(120);
        p.check_seconds = p.check_seconds.clamp(15, 3600);
        p.size = p.size.clamp(100, 200);
        p.sleep_minutes = p.sleep_minutes.min(1440);
        p.hide_minutes = p.hide_minutes.min(1440);
        p
    }
    fn persist(&self) -> Fallible<()> {
        let dir = folder().ok_or("Missing LOCALAPPDATA")?;
        let tmp = dir.join(format!("rust-{}.tmp", std::process::id()));
        fs::create_dir_all(&dir)?;
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, dir.join("rust-preview.json"))?;
        Ok(())
    }
    fn save(&self) {
        let _ = self.persist();
    }
}
#[derive(Default)]
struct Desktop {
    prefs: Preferences,
    enabled: bool,
    hidden: bool,
    paused: bool,
    icon: HICON,
    health_allowed: bool,
    health_balloon: bool,
    taskbar: u32,
    status: String,
}
thread_local! {static STATE:RefCell<Desktop>=RefCell::new(Desktop::default());}
pub fn configure_health(allowed: bool) {
    STATE.with_borrow_mut(|s| {
        s.health_allowed = allowed;
        health::configure(
            if allowed && s.prefs.check_health {
                &s.prefs.endpoints
            } else {
                &[]
            },
            s.prefs.check_seconds,
        );
    })
}
pub fn hidden() -> bool {
    STATE.with_borrow(|s| s.hidden)
}
pub fn timeouts() -> (u64, u64) {
    STATE.with_borrow(|s| (s.prefs.sleep_minutes, s.prefs.hide_minutes))
}
pub fn accepts(name: &str) -> bool {
    STATE.with_borrow(|s| {
        if name == "Mail" {
            s.prefs.receive_mail
        } else {
            s.prefs.sources.iter().any(|a| a == name)
        }
    })
}
pub fn lead() -> u32 {
    STATE.with_borrow(|s| s.prefs.meeting_minutes)
}
unsafe fn sources(m: HMENU) -> windows::core::Result<()> {
    let sub = CreatePopupMenu()?;
    AppendMenuW(m, MF_POPUP, sub.0 as usize, w!("Desktop alerts"))?;
    for (i, name) in std::iter::once("Mail").chain(alerts::SOURCES).enumerate() {
        let label = if i == 0 {
            "Accept local mail notifications"
        } else {
            name
        };
        AppendMenuW(
            sub,
            if accepts(name) { MF_CHECKED } else { MF_STRING },
            7000 + i,
            &HSTRING::from(label),
        )?;
        if i == 0 {
            AppendMenuW(sub, MF_SEPARATOR, 0, None)?;
        }
    }
    let lead_menu = CreatePopupMenu()?;
    AppendMenuW(sub, MF_POPUP, lead_menu.0 as usize, w!("Meeting reminder"))?;
    let mut options = vec![0, 1, 2, 3, 5, 10, 15, 20, 30, 45, 60, 90, 120, lead()];
    options.sort_unstable();
    options.dedup();
    for v in options {
        let label = if v == 0 {
            "Off".to_string()
        } else {
            format!("{v} min before")
        };
        AppendMenuW(
            lead_menu,
            if v == lead() { MF_CHECKED } else { MF_STRING },
            7100 + v as usize,
            &HSTRING::from(label.as_str()),
        )?;
    }
    Ok(())
}
pub fn wake() {
    STATE.with_borrow_mut(|s| s.hidden = false);
    pointer::touch()
}
pub fn auto_hide() {
    STATE.with_borrow_mut(|s| s.hidden = true)
}
pub fn quiet() -> bool {
    STATE.with_borrow(|s| s.prefs.quiet)
}
pub fn paused() -> bool {
    STATE.with_borrow(|s| s.paused)
}
pub fn app_icon() -> HICON {
    STATE.with_borrow(|s| s.icon)
}
pub fn alerts() -> bool {
    STATE.with_borrow(|s| s.prefs.alerts)
}
pub fn celebrate() -> bool {
    STATE.with_borrow(|s| s.prefs.celebrate)
}
pub fn follow() -> bool {
    STATE.with_borrow(|s| s.prefs.follow)
}
pub fn toggle_pause() {
    STATE.with_borrow_mut(|s| s.paused = !s.paused)
}
pub fn toggle_option(alert: bool, celebrate: bool) {
    STATE.with_borrow_mut(|s| {
        let p = &mut s.prefs;
        if alert {
            p.alerts = !p.alerts
        } else if celebrate {
            p.celebrate = !p.celebrate
        } else {
            p.follow = !p.follow
        }
        if s.enabled {
            p.save()
        }
    })
}
pub unsafe fn status(hwnd: HWND, status: String) {
    if STATE.with_borrow(|s| s.status != status) {
        STATE.with_borrow_mut(|s| s.status = status);
        tray(hwnd, NIM_MODIFY);
    }
}
pub unsafe fn balloon(hwnd: HWND, source: &str) {
    notify(
        hwnd,
        &format!("{source} needs attention. Click to switch apps."),
        false,
    )
}
pub unsafe fn notify(hwnd: HWND, text: &str, warning: bool) {
    STATE.with_borrow_mut(|s| s.health_balloon = warning);
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_INFO,
        dwInfoFlags: if warning { NIIF_WARNING } else { NIIF_INFO },
        ..Default::default()
    };
    for (dest, ch) in data.szInfoTitle.iter_mut().zip(
        (if warning {
            "AWESOM-O 3000 · Health alarm"
        } else {
            "AWESOM-O 3000"
        })
        .encode_utf16(),
    ) {
        *dest = ch
    }
    for (dest, ch) in data.szInfo.iter_mut().zip(text.encode_utf16().take(255)) {
        *dest = ch
    }
    let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
}
unsafe fn tray(hwnd: HWND, action: NOTIFY_ICON_MESSAGE) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: STATE.with_borrow(|s| s.icon),
        ..Default::default()
    };
    for (dest, ch) in data.szTip.iter_mut().zip(
        STATE
            .with_borrow(|s| {
                format!(
                    "AWESOM-O 3000 · {}",
                    if s.status.is_empty() {
                        "Rust"
                    } else {
                        &s.status
                    }
                )
            })
            .encode_utf16()
            .take(127),
    ) {
        *dest = ch
    }
    Shell_NotifyIconW(action, &data).as_bool()
}
unsafe fn icon() -> windows::core::Result<HICON> {
    let bytes = include_bytes!("../assets/robot.ico");
    let entries = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let item = bytes[6..]
        .chunks_exact(16)
        .take(entries)
        .min_by_key(|e| e[0].abs_diff(32))
        .unwrap();
    let start = u32::from_le_bytes(item[12..16].try_into().unwrap()) as usize;
    let len = u32::from_le_bytes(item[8..12].try_into().unwrap()) as usize;
    CreateIconFromResourceEx(
        &bytes[start..start + len],
        true,
        0x30000,
        32,
        32,
        LR_DEFAULTCOLOR,
    )
}
pub unsafe fn init(hwnd: HWND, testing: bool) -> Fallible<()> {
    let image = icon()?;
    STATE.with_borrow_mut(|s| {
        s.enabled = !testing;
        s.icon = image;
        s.taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
        if !testing {
            s.prefs = Preferences::load()
        }
    });
    if !tray(hwnd, NIM_ADD) {
        return Err("Unable to create the AWESOM-O tray icon".into());
    }
    place(hwnd)?;
    Ok(())
}
unsafe fn place(hwnd: HWND) -> windows::core::Result<()> {
    let mut area = RECT::default();
    SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        Some((&mut area as *mut RECT).cast()),
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
    )?;
    let (size, position, top) =
        STATE.with_borrow(|s| (s.prefs.size, s.prefs.position, s.prefs.on_top));
    let fallback = (area.right - 137, area.bottom - 35);
    let (x, y) = position
        .filter(|&(x, y)| !MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL).is_invalid())
        .unwrap_or(fallback);
    SetWindowPos(
        hwnd,
        if top { HWND_TOPMOST } else { HWND_NOTOPMOST },
        x.saturating_sub(226 * size / 184),
        y.saturating_sub(264 * size / 184),
        452 * size / 184,
        288 * size / 184,
        SWP_NOACTIVATE,
    )
}
pub unsafe fn save_position(hwnd: HWND) {
    let mut r = RECT::default();
    if GetWindowRect(hwnd, &mut r).is_ok() {
        STATE.with_borrow_mut(|s| {
            let size = s.prefs.size;
            s.prefs.position = Some((r.left + 226 * size / 184, r.top + 264 * size / 184));
            if s.enabled {
                s.prefs.save()
            }
        })
    }
}
unsafe fn menu(hwnd: HWND) -> windows::core::Result<()> {
    let m = CreatePopupMenu()?;
    let (top, quiet, sound, size, hidden, paused, status) = STATE.with_borrow(|s| {
        (
            s.prefs.on_top,
            s.prefs.quiet,
            s.prefs.sound,
            s.prefs.size,
            s.hidden,
            s.paused,
            s.status.clone(),
        )
    });
    let add = |id: usize, label: &str, checked: bool| {
        AppendMenuW(
            m,
            if checked { MF_CHECKED } else { MF_STRING },
            id,
            &HSTRING::from(label),
        )
    };
    if !status.is_empty() {
        AppendMenuW(m, MF_GRAYED, 0, &HSTRING::from(status.as_str()))?;
    }
    add(12, "Agent activity…", false)?;
    add(13, &health::label(), false)?;
    add(
        14,
        if excel::connected() {
            "Disconnect Excel"
        } else {
            "Connect to running Excel"
        },
        false,
    )?;
    add(15, "Point to selected Excel cell", false)?;
    sources(m)?;
    for (i, c) in ACTIONS.iter().take(4).enumerate() {
        add(
            i + 1,
            c.0,
            MODE.load(Ordering::Relaxed) % ACTIONS.len() == i,
        )?;
    }
    AppendMenuW(m, MF_SEPARATOR, 0, None)?;
    for (name, range) in [
        ("Reactions", 4..13),
        ("Gestures", 13..24),
        ("Work", 24..35),
        ("Results and helpers", 35..travel::FETCH),
        ("Travel", travel::FETCH..ACTIONS.len()),
    ] {
        let sub = CreatePopupMenu()?;
        AppendMenuW(m, MF_POPUP, sub.0 as usize, &HSTRING::from(name))?;
        for i in range {
            if matches!(ACTIONS[i].0, "Wiring" | "Welding") {
                continue;
            }
            AppendMenuW(
                sub,
                if MODE.load(Ordering::Relaxed) % ACTIONS.len() == i {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                1000 + i,
                &HSTRING::from(ACTIONS[i].0),
            )?;
        }
    }
    AppendMenuW(m, MF_SEPARATOR, 0, None)?;
    let gestures = CreatePopupMenu()?;
    AppendMenuW(m, MF_POPUP, gestures.0 as usize, w!("Idle gestures"))?;
    for (i, g) in idle::GESTURES.iter().enumerate() {
        AppendMenuW(gestures, MF_STRING, 2000 + i, &HSTRING::from(*g))?;
    }
    let (sleep, hide) = timeouts();
    for (base, label, value) in [(3000, "Sleep after", sleep), (5000, "Hide after", hide)] {
        let sub = CreatePopupMenu()?;
        AppendMenuW(m, MF_POPUP, sub.0 as usize, &HSTRING::from(label))?;
        let mut times = vec![0, 1, 5, 10, 15, 30, 60, value];
        times.sort_unstable();
        times.dedup();
        for minutes in times {
            let label = if minutes == 0 {
                "Never".to_owned()
            } else {
                format!("{minutes} min")
            };
            AppendMenuW(
                sub,
                if value == minutes {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                base + minutes as usize,
                &HSTRING::from(label.as_str()),
            )?;
        }
    }
    add(5, "Always on top", top)?;
    add(6, "Quiet idle", quiet)?;
    add(7, "Sound effects", sound)?;
    add(8, "Pause agent reactions", paused)?;
    for n in [100, 140, 184, 200] {
        add(n, &format!("Height  {n} px"), size == n as i32)?;
    }
    AppendMenuW(m, MF_SEPARATOR, 0, None)?;
    add(9, "Reset position", false)?;
    add(
        10,
        if hidden {
            "Show assistant"
        } else {
            "Hide assistant"
        },
        false,
    )?;
    match update::ready() {
        Some(version) => add(16, &format!("Restart to update to {version}"), false)?,
        None => AppendMenuW(
            m,
            MF_GRAYED,
            0,
            &HSTRING::from(concat!("Version ", env!("CARGO_PKG_VERSION"))),
        )?,
    }
    add(11, "Exit", false)?;
    let mut pt = POINT::default();
    GetCursorPos(&mut pt)?;
    let _ = SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    )
    .0;
    DestroyMenu(m)?;
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    command(hwnd, id)
}
pub unsafe fn command(hwnd: HWND, id: i32) -> windows::core::Result<()> {
    pointer::touch();
    match id {
        7000..=7010 | 7100..=7220 => STATE.with_borrow_mut(|s| {
            if id == 7000 {
                s.prefs.receive_mail = !s.prefs.receive_mail
            } else if id >= 7100 {
                s.prefs.meeting_minutes = (id - 7100) as u32
            } else {
                let name = alerts::SOURCES[(id - 7001) as usize];
                if s.prefs.sources.iter().any(|n| n == name) {
                    s.prefs.sources.retain(|n| n != name)
                } else {
                    s.prefs.sources.push(name.into())
                }
            }
            if s.enabled {
                s.prefs.save()
            }
        }),
        2000..=2006 => {
            STATE.with_borrow_mut(|s| s.hidden = false);
            idle::request((id - 2000) as usize)
        }
        3000..=4440 | 5000..=6440 => STATE.with_borrow_mut(|s| {
            if id >= 5000 {
                s.prefs.hide_minutes = (id - 5000) as u64
            } else {
                s.prefs.sleep_minutes = (id - 3000) as u64
            }
            if s.enabled {
                s.prefs.save()
            }
        }),
        n if n >= 1000 && (n - 1000) < ACTIONS.len() as i32 => {
            MODE.store((n - 1000) as usize, Ordering::Relaxed);
            STATE.with_borrow_mut(|s| s.hidden = false);
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
        1..=4 => {
            MODE.store(id as usize - 1, Ordering::Relaxed);
            STATE.with_borrow_mut(|s| s.hidden = false);
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
        5..=9 | 100 | 140 | 184 | 200 => {
            STATE.with_borrow_mut(|s| {
                match id {
                    5 => s.prefs.on_top = !s.prefs.on_top,
                    6 => s.prefs.quiet = !s.prefs.quiet,
                    7 => s.prefs.sound = !s.prefs.sound,
                    8 => s.paused = !s.paused,
                    9 => s.prefs.position = None,
                    _ => s.prefs.size = id,
                }
                if s.enabled {
                    s.prefs.save()
                }
            });
            if id == 7 {
                crate::audio::play("Enable")
            }
            if !matches!(id, 6..=8) {
                place(hwnd)?;
                save_position(hwnd)
            }
        }
        10 => {
            let hidden = hidden();
            STATE.with_borrow_mut(|s| s.hidden = !hidden);
            MODE.store(if hidden { 0 } else { travel::FETCH }, Ordering::Relaxed);
        }
        11 => DestroyWindow(hwnd)?,
        12 => panel::open(),
        13 => settings::open(hwnd),
        14 | 15 => excel::command(hwnd, id == 15),
        16 => match update::install() {
            Ok(()) => DestroyWindow(hwnd)?,
            Err(e) => {
                MessageBoxW(hwnd, &HSTRING::from(e), w!("Update failed"), MB_ICONWARNING);
            }
        },
        _ => {}
    }
    Ok(())
}
pub unsafe fn handle(hwnd: HWND, msg: u32, l: LPARAM) -> bool {
    match msg {
        CALLBACK => {
            match l.0 as u32 {
                WM_RBUTTONUP => {
                    let _ = menu(hwnd);
                }
                WM_LBUTTONDBLCLK => {
                    let name = ACTIONS[MODE.load(Ordering::Relaxed) % ACTIONS.len()].0;
                    if hidden() || matches!(name, "Fetch" | "Sleep") {
                        wake();
                        MODE.store(0, Ordering::Relaxed)
                    } else {
                        panel::open()
                    }
                }
                NIN_BALLOONUSERCLICK => {
                    if STATE.with_borrow(|s| s.health_balloon) {
                        settings::open(hwnd)
                    } else if !panel::focus_waiting() {
                        panel::open()
                    }
                }
                _ => {}
            }
            true
        }
        WM_EXITSIZEMOVE => {
            save_position(hwnd);
            false
        }
        WM_DESTROY => {
            settings::close();
            panel::close();
            if STATE.with_borrow(|s| !s.icon.is_invalid()) {
                tray(hwnd, NIM_DELETE);
                let _ = DestroyIcon(STATE.with_borrow(|s| s.icon));
            }
            false
        }
        _ if msg != 0 && STATE.with_borrow(|s| s.taskbar == msg) => {
            tray(hwnd, NIM_ADD);
            true
        }
        _ => false,
    }
}
pub fn sound() -> bool {
    STATE.with_borrow(|s| s.prefs.sound)
}
