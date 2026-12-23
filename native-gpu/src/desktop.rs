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
    voice: String,
    outfit: String,
    /// Minutes since midnight, or 0 for no daily report.
    report_at: u32,
    briefing: bool,
    /// Step aside during calls.
    manners: bool,
    /// Stay out of shared screens, recordings and screenshots.
    unseen: bool,
    /// Apps that use the microphone all day.
    ignored: Vec<String>,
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
            voice: voice::VOICES[0].into(),
            outfit: outfit::OUTFITS[0].into(),
            report_at: 1020,
            briefing: true,
            manners: true,
            unseen: true,
            ignored: vec![],
        }
    }
}
pub fn folder() -> Option<PathBuf> {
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
        p.report_at = p.report_at.min(1439);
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
    /// The user is in a call or gives a presentation.
    call: bool,
    /// The user called him back during the call.
    insisted: bool,
    listening: Vec<String>,
}
impl Desktop {
    fn aside(&self) -> bool {
        self.call && self.prefs.manners && !self.insisted
    }
    /// Comes when the user asks, also during a call.
    fn appear(&mut self) {
        self.hidden = false;
        self.insisted = self.call
    }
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
    STATE.with_borrow(|s| s.hidden || s.aside())
}
/// He is away because of a call.
pub fn aside() -> bool {
    STATE.with_borrow(|s| s.aside())
}
pub fn set_call(call: bool) {
    STATE.with_borrow_mut(|s| {
        s.call = call;
        s.insisted &= call
    })
}
pub fn watch_calls(watch: &mut manners::Watch, now: u64) {
    let ignored = STATE.with_borrow(|s| s.prefs.ignored.clone());
    set_call(watch.poll(now, &ignored));
    STATE.with_borrow_mut(|s| s.listening.clone_from(&watch.apps))
}
/// Older versions of Windows would show a black box instead of nothing.
fn can_veil() -> bool {
    static NEW: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *NEW.get_or_init(|| {
        use windows_sys::Win32::System::Registry::*;
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        let mut text = [0u16; 16];
        let mut size = std::mem::size_of_val(&text) as u32;
        let code = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion").as_ptr(),
                wide("CurrentBuildNumber").as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                text.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let build = String::from_utf16_lossy(&text);
        code == 0
            && build
                .trim_end_matches('\0')
                .parse()
                .is_ok_and(|n: u32| n >= 19041)
    })
}
/// Keeps a window out of shared screens. It stays visible on the monitor itself.
pub unsafe fn veil(hwnd: HWND, done: &mut Option<bool>) {
    let unseen = STATE.with_borrow(|s| s.prefs.unseen) && can_veil();
    if done.replace(unseen) != Some(unseen) {
        let _ = SetWindowDisplayAffinity(
            hwnd,
            if unseen {
                WDA_EXCLUDEFROMCAPTURE
            } else {
                WDA_NONE
            },
        );
    }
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
pub fn on_top() -> bool {
    STATE.with_borrow(|s| s.prefs.on_top)
}
pub fn taste() -> companion::Taste {
    STATE.with_borrow(|s| companion::Taste {
        voice: s.prefs.voice.clone(),
        quiet: s.prefs.quiet,
        celebrate: s.prefs.celebrate,
        paused: s.paused,
        report: Some(s.prefs.report_at).filter(|m| *m > 0),
        briefing: s.prefs.briefing,
    })
}
pub fn outfit(date: &str) -> &'static str {
    let mut parts = date.split('-').filter_map(|n| n.parse().ok());
    let mut next = || parts.next().unwrap_or(0);
    let (year, month, day) = (next(), next(), next());
    STATE.with_borrow(|s| outfit::wear(&s.prefs.outfit, year, month, day))
}
/// Today's counts, and the unfinished work of the last days.
pub fn load_day() -> stats::Day {
    folder()
        .and_then(|dir| fs::read(dir.join("today.json")).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}
pub fn save_day(day: &stats::Day) {
    if let Some(dir) = folder() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(
            dir.join("today.json"),
            serde_json::to_vec(day).unwrap_or_default(),
        );
    }
}
fn local(unix: u64) -> Option<SYSTEMTIME> {
    use windows::Win32::System::Time::*;
    let ticks = (unix + 11_644_473_600) * 10_000_000;
    let file = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    let ok = unsafe {
        FileTimeToSystemTime(&file, &mut utc).is_ok()
            && SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).is_ok()
    };
    ok.then_some(local)
}
fn today(time: &SYSTEMTIME) -> bool {
    let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (time.wYear, time.wMonth, time.wDay) == (now.wYear, now.wMonth, now.wDay)
}
/// Minutes since midnight, if it is today.
pub fn minutes_today(unix: u64) -> Option<u32> {
    local(unix)
        .filter(today)
        .map(|t| t.wHour as u32 * 60 + t.wMinute as u32)
}
/// "at 14:20" today, or the date.
pub fn local_time(unix: u64) -> String {
    let Some(local) = local(unix) else {
        return "later".into();
    };
    if today(&local) {
        format!("at {:02}:{:02}", local.wHour, local.wMinute)
    } else {
        format!(
            "on {:02}/{:02} at {:02}:{:02}",
            local.wDay, local.wMonth, local.wHour, local.wMinute
        )
    }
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
    if aside() {
        return;
    }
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
/// Apps that use the microphone or camera now, and the ones that the user told him to ignore.
fn microphone_apps() -> Vec<(String, bool)> {
    STATE.with_borrow(|s| {
        let ignored = &s.prefs.ignored;
        let new = s.listening.iter().filter(|a| !ignored.contains(a));
        ignored
            .iter()
            .map(|a| (a.clone(), true))
            .chain(new.map(|a| (a.clone(), false)))
            .take(20)
            .collect()
    })
}
const REPORTS: [u32; 7] = [0, 960, 990, 1020, 1050, 1080, 1200];
const TIMERS: [u32; 4] = [15, 25, 50, 90];
unsafe fn companion_menu(m: HMENU) -> windows::core::Result<()> {
    let group = |label: &str| -> windows::core::Result<HMENU> {
        let sub = CreatePopupMenu()?;
        AppendMenuW(m, MF_POPUP, sub.0 as usize, &HSTRING::from(label))?;
        Ok(sub)
    };
    let add = |sub: HMENU, id: usize, label: &str, checked: bool| {
        AppendMenuW(
            sub,
            if checked { MF_CHECKED } else { MF_STRING },
            id,
            &HSTRING::from(label),
        )
    };
    let (voice, outfit, report) = STATE.with_borrow(|s| {
        (
            s.prefs.voice.clone(),
            s.prefs.outfit.clone(),
            s.prefs.report_at,
        )
    });
    let (briefing, manners, unseen) =
        STATE.with_borrow(|s| (s.prefs.briefing, s.prefs.manners, s.prefs.unseen));
    let apps = microphone_apps();
    AppendMenuW(m, MF_SEPARATOR, 0, None)?;
    let left = companion::focus_left();
    let sub = group(&match left {
        Some(minutes) => format!("Focus timer ({minutes} min left)"),
        None => "Focus timer".into(),
    })?;
    for minutes in TIMERS {
        add(
            sub,
            8100 + minutes as usize,
            &format!("{minutes} min"),
            false,
        )?;
    }
    if left.is_some() {
        add(sub, 8100, "Stop", false)?;
    }
    let sub = group("Daily report")?;
    add(sub, 8000, "Show today", false)?;
    AppendMenuW(sub, MF_SEPARATOR, 0, None)?;
    let mut times = REPORTS.to_vec();
    if !times.contains(&report) {
        times.push(report)
    }
    for at in times {
        let label = if at == 0 {
            "Off".into()
        } else {
            format!("At {:02}:{:02}", at / 60, at % 60)
        };
        add(sub, 10000 + at as usize, &label, at == report)?;
    }
    let sub = group("Morning briefing")?;
    add(sub, 8003, "Show now", false)?;
    add(sub, 8004, "Every morning", briefing)?;
    let sub = group("Calls and screen sharing")?;
    add(sub, 8030, "Step aside during calls", manners)?;
    add(
        sub,
        8031,
        "Stay out of shared screens and screenshots",
        unseen,
    )?;
    if !apps.is_empty() {
        AppendMenuW(sub, MF_SEPARATOR, 0, None)?;
    }
    for (i, (name, ignored)) in apps.iter().enumerate() {
        add(sub, 8040 + i, &format!("{name} is not a call"), *ignored)?;
    }
    let sub = group("Voice")?;
    for (i, name) in voice::VOICES.iter().enumerate() {
        add(sub, 8010 + i, name, *name == voice)?;
    }
    let sub = group("Outfit")?;
    for (i, name) in outfit::OUTFITS.iter().enumerate() {
        add(sub, 8020 + i, name, *name == outfit)?;
    }
    add(m, 8001, "Pitch a movie", false)?;
    let claude = setup::Settings::user("Claude");
    add(
        m,
        8002,
        "Show Claude limits on his gauge",
        claude.is_ok_and(|s| s.reads_limits()),
    )
}
/// Asks before it changes the settings of Claude Code.
unsafe fn claude_limits(hwnd: HWND) {
    let result = setup::Settings::user("Claude").and_then(|s| {
        let enable = !s.reads_limits();
        let note = format!(
            "{}\n\n{}\n\nThe file is backed up before changes.",
            if enable {
                "Add a status line to Claude Code? It shows your 5-hour and weekly limit, and passes them to AWESOM-O. It appears in the terminal, for Claude subscriptions."
            } else {
                "Remove the AWESOM-O status line from Claude Code?"
            },
            s.path.display()
        );
        if MessageBoxW(
            hwnd,
            &HSTRING::from(note),
            w!("AWESOM-O 3000"),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        ) == IDYES
        {
            s.read_limits(enable)?
        }
        Ok(())
    });
    if let Err(e) = result {
        MessageBoxW(
            hwnd,
            &HSTRING::from(e.to_string()),
            w!("AWESOM-O 3000"),
            MB_ICONWARNING,
        );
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
            s.hidden || s.aside(),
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
    add(8005, "Ask a question…", false)?;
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
        ("Travel", travel::FETCH..travel::RETURN + 1),
        ("Shows", travel::RETURN + 1..ACTIONS.len()),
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
    companion_menu(m)?;
    AppendMenuW(m, MF_SEPARATOR, 0, None)?;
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
        8000 | 8001 | 8003 | 8100..=8190 => {
            STATE.with_borrow_mut(Desktop::appear);
            companion::request(match id {
                8000 => companion::Request::Report,
                8001 => companion::Request::Pitch,
                8003 => companion::Request::Briefing,
                _ => companion::Request::Focus((id - 8100) as u32),
            })
        }
        8002 => claude_limits(hwnd),
        8005 => {
            STATE.with_borrow_mut(Desktop::appear);
            let _ = ask::open(hwnd);
        }
        8040..=8059 => {
            let apps = microphone_apps();
            STATE.with_borrow_mut(|s| {
                if let Some((name, ignored)) = apps.get((id - 8040) as usize) {
                    if *ignored {
                        s.prefs.ignored.retain(|a| a != name)
                    } else {
                        s.prefs.ignored.push(name.clone())
                    }
                    if s.enabled {
                        s.prefs.save()
                    }
                }
            })
        }
        8004 | 8010..=8012 | 8020..=8025 | 8030 | 8031 | 10000..=11439 => {
            STATE.with_borrow_mut(|s| {
                match id {
                    8004 => s.prefs.briefing = !s.prefs.briefing,
                    8030 => s.prefs.manners = !s.prefs.manners,
                    8031 => s.prefs.unseen = !s.prefs.unseen,
                    8010..=8012 => s.prefs.voice = voice::VOICES[(id - 8010) as usize].into(),
                    8020..=8025 => s.prefs.outfit = outfit::OUTFITS[(id - 8020) as usize].into(),
                    _ => s.prefs.report_at = (id - 10000) as u32,
                }
                if s.enabled {
                    s.prefs.save()
                }
            })
        }
        2000..=2006 => {
            STATE.with_borrow_mut(Desktop::appear);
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
            STATE.with_borrow_mut(Desktop::appear);
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
        1..=4 => {
            MODE.store(id as usize - 1, Ordering::Relaxed);
            STATE.with_borrow_mut(Desktop::appear);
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
            STATE.with_borrow_mut(|s| if hidden { s.appear() } else { s.hidden = true });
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
                        STATE.with_borrow_mut(Desktop::appear);
                        pointer::touch();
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
/// He makes no noise during a call.
pub fn audible() -> bool {
    STATE.with_borrow(|s| s.prefs.sound && !s.aside())
}
