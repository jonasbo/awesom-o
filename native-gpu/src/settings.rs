use super::*;
use std::cell::Cell;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::System::Registry::*;
thread_local! {
 static WINDOW:Cell<HWND>=Cell::new(HWND::default());
 static OWNER:Cell<HWND>=Cell::new(HWND::default());
 static FONTS:Cell<[HFONT;3]>=Cell::new([HFONT::default();3]);
 static BG:Cell<HBRUSH>=Cell::new(HBRUSH::default());
 static INITIAL:Cell<bool>=const{Cell::new(false)};
}
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("AWESOM-O 3000 Rust");
fn startup_command() -> Fallible<String> {
    let exe = std::env::current_exe()?;
    Ok(format!(
        "\"{}\"",
        exe.to_str().ok_or("Invalid executable path")?
    ))
}
// Whether Windows starts this copy. An entry for another copy doesn't count, so that turning the
// setting on in an installed copy takes over from one that was started by hand before.
unsafe fn startup() -> bool {
    let mut buf = [0u16; 1024];
    let mut bytes = std::mem::size_of_val(&buf) as u32;
    let status = RegGetValueW(
        HKEY_CURRENT_USER,
        RUN.0,
        NAME.0,
        RRF_RT_REG_SZ,
        std::ptr::null_mut(),
        buf.as_mut_ptr().cast(),
        &mut bytes,
    );
    let text = String::from_utf16_lossy(&buf[..(bytes as usize / 2).min(buf.len())]);
    status == 0
        && startup_command().is_ok_and(|c| c.eq_ignore_ascii_case(text.trim_end_matches('\0')))
}
/// For the uninstaller.
pub fn forget_startup() {
    unsafe {
        if startup() {
            let _ = change_startup(false);
        }
    }
}
unsafe fn change_startup(enable: bool) -> Fallible<()> {
    let status = if enable {
        let value = HSTRING::from(startup_command()?);
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN.0,
            NAME.0,
            REG_SZ,
            value.as_ptr().cast(),
            ((value.len() + 1) * 2) as u32,
        )
    } else {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN.0, NAME.0)
    };
    if status != 0 {
        return Err(std::io::Error::from_raw_os_error(status as i32).into());
    }
    Ok(())
}
pub unsafe fn dialog(msg: &MSG) -> bool {
    let h = WINDOW.get();
    if h.is_invalid() || !IsWindowVisible(h).as_bool() || GetForegroundWindow() != h {
        return false;
    }
    if msg.message == WM_KEYDOWN && msg.wParam.0 == 27 {
        let _ = ShowWindow(h, SW_HIDE);
        return true;
    }
    IsDialogMessageW(h, msg).as_bool()
}
pub unsafe fn close() {
    if !WINDOW.get().is_invalid() {
        let _ = DestroyWindow(WINDOW.get());
    }
}
unsafe fn set(id: i32, text: &str) {
    let _ = SetDlgItemTextW(WINDOW.get(), id, &HSTRING::from(text));
}
unsafe fn text(id: i32) -> Fallible<String> {
    let child = GetDlgItem(WINDOW.get(), id)?;
    let mut buf = vec![0u16; GetWindowTextLengthW(child) as usize + 1];
    let n = GetWindowTextW(child, &mut buf);
    Ok(String::from_utf16(&buf[..n as usize])?)
}
unsafe fn check(id: i32, value: bool) {
    if let Ok(c) = GetDlgItem(WINDOW.get(), id) {
        SendMessageW(c, BM_SETCHECK, WPARAM(value as usize), LPARAM(0));
    }
}
unsafe fn checked(id: i32) -> bool {
    GetDlgItem(WINDOW.get(), id)
        .is_ok_and(|c| SendMessageW(c, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == 1)
}
pub unsafe fn update() {
    if !WINDOW.get().is_invalid() {
        set(31, &health::report())
    }
}
unsafe fn load() {
    let enabled = STATE.with_borrow(|s| s.enabled);
    INITIAL.set(enabled && startup());
    STATE.with_borrow(|s| {
        let p = &s.prefs;
        for (i, v) in [
            p.size as u64,
            p.sleep_minutes,
            p.hide_minutes,
            p.meeting_minutes as u64,
            p.check_seconds as u64,
        ]
        .into_iter()
        .enumerate()
        {
            set(10 + i as i32, &v.to_string());
        }
        for (i, on) in [
            p.sound,
            p.alerts,
            p.quiet,
            p.celebrate,
            p.follow,
            p.on_top,
            p.receive_mail,
            INITIAL.get(),
            p.check_health,
        ]
        .into_iter()
        .enumerate()
        {
            check(20 + i as i32, on);
        }
        for (i, name) in alerts::SOURCES.iter().enumerate() {
            check(40 + i as i32, p.sources.iter().any(|s| s == name));
        }
        set(30, &p.endpoints.join("\r\n"));
    });
    let _ = EnableWindow(GetDlgItem(WINDOW.get(), 27).unwrap_or_default(), enabled);
    update();
    if !STATE.with_borrow(|s| s.health_allowed) {
        set(31, "Preview mode. Monitoring is inactive.")
    }
}
unsafe fn number(id: i32, name: &str, min: u32, max: u32) -> Fallible<u32> {
    text(id)?
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| (min..=max).contains(v))
        .ok_or_else(|| format!("{name} must be between {min} and {max}.").into())
}
unsafe fn save() -> Fallible<()> {
    let data = text(30)?;
    let mut urls = Vec::new();
    for line in data.lines().map(str::trim).filter(|s| !s.is_empty()) {
        if !urls.iter().any(|u| u == line) {
            urls.push(line.to_string())
        }
    }
    if !health::validate(&urls, checked(28)) {
        return Err("Use up to 32 HTTPS URLs without credentials or fragments. Add a URL or turn monitoring off.".into());
    }
    let size = number(10, "Height", 100, 200)? as i32;
    let sleep = number(11, "Sleep timer", 0, 1440)?;
    let hide = number(12, "Hide timer", 0, 1440)?;
    let lead = number(13, "Meeting reminder", 0, 120)?;
    let interval = number(14, "Check interval", 15, 3600)?;
    let enabled = STATE.with_borrow(|s| s.enabled);
    if enabled && checked(27) != INITIAL.get() {
        change_startup(checked(27))?;
        INITIAL.set(checked(27));
    }
    let sound_changed = checked(20) != sound();
    let mut p = STATE.with_borrow(|s| s.prefs.clone());
    p.size = size;
    p.sleep_minutes = sleep.into();
    p.hide_minutes = hide.into();
    p.meeting_minutes = lead;
    p.check_seconds = interval;
    p.sound = checked(20);
    p.alerts = checked(21);
    p.quiet = checked(22);
    p.celebrate = checked(23);
    p.follow = checked(24);
    p.on_top = checked(25);
    p.receive_mail = checked(26);
    p.check_health = checked(28);
    p.endpoints = urls;
    p.sources = alerts::SOURCES
        .iter()
        .enumerate()
        .filter(|(i, _)| checked(40 + *i as i32))
        .map(|(_, n)| n.to_string())
        .collect();
    if enabled {
        p.persist()?
    }
    let allowed = STATE.with_borrow_mut(|s| {
        s.prefs = p;
        s.health_allowed
    });
    configure_health(allowed);
    if enabled {
        if sound_changed {
            audio::play("Enable")
        }
        pointer::touch();
        if MODE.load(Ordering::Relaxed) == reactions::index("Sleep").unwrap() {
            MODE.store(0, Ordering::Relaxed)
        }
        if panel::visible() {
            panel::settings()
        }
        place(OWNER.get())?;
    }
    Ok(())
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => {
            let _ = ShowWindow(h, SW_HIDE);
        }
        WM_COMMAND if w.0 >> 16 == 0 => match w.0 & 65535 {
            1 => match save() {
                Ok(()) => {
                    let _ = ShowWindow(h, SW_HIDE);
                }
                Err(e) => {
                    MessageBoxW(
                        h,
                        &HSTRING::from(e.to_string()),
                        w!("Check settings"),
                        MB_ICONWARNING,
                    );
                }
            },
            2 => {
                let _ = ShowWindow(h, SW_HIDE);
            }
            3 => {
                wake();
                MODE.store(reactions::index("Alarm").unwrap(), Ordering::Relaxed);
            }
            _ => {}
        },
        WM_CTLCOLORSTATIC => {
            let dc = HDC(w.0 as _);
            let _ = SetBkMode(dc, TRANSPARENT);
            let _ = SetTextColor(dc, COLORREF(0x00383b20));
            return LRESULT(BG.get().0 as isize);
        }
        WM_DESTROY => {
            WINDOW.set(HWND::default());
            for f in FONTS.take() {
                let _ = DeleteObject(f);
            }
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}
unsafe fn create(test: bool) -> Fallible<HWND> {
    let instance: HINSTANCE = GetModuleHandleW(None)?.into();
    let class = w!("AwesomoRustSettings");
    let bg = CreateSolidBrush(COLORREF(0x00eff6f6));
    BG.set(bg);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class,
        hIcon: app_icon(),
        hbrBackground: bg,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(Error::from_win32().into());
    }
    let style = WS_CAPTION | WS_SYSMENU;
    let mut r = RECT {
        right: 780,
        bottom: 562,
        ..Default::default()
    };
    AdjustWindowRect(&mut r, style, false)?;
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let panel = CreateWindowExW(
        if test {
            WS_EX_TOOLWINDOW
        } else {
            WS_EX_CONTROLPARENT
        },
        class,
        w!("AWESOM-O 3000   /   Settings"),
        style,
        if test {
            -16000
        } else {
            (GetSystemMetrics(SM_CXSCREEN) - w) / 2
        },
        if test {
            -16000
        } else {
            (GetSystemMetrics(SM_CYSCREEN) - h) / 2
        },
        w,
        h,
        None,
        None,
        instance,
        None,
    )?;
    WINDOW.set(panel);
    let fonts = [(-16, 400), (-23, 700), (-16, 600)].map(|(size, weight)| {
        CreateFontW(
            size,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            w!("Segoe UI"),
        )
    });
    FONTS.set(fonts);
    let control = |id: i32,
                   class: PCWSTR,
                   label: &str,
                   x,
                   y,
                   w,
                   h,
                   style: WINDOW_STYLE,
                   font: usize|
     -> windows::core::Result<HWND> {
        let child = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            &HSTRING::from(label),
            style | WS_CHILD | WS_VISIBLE,
            x,
            y,
            w,
            h,
            panel,
            HMENU(id as usize as _),
            instance,
            None,
        )?;
        SendMessageW(child, WM_SETFONT, WPARAM(fonts[font].0 as usize), LPARAM(1));
        Ok(child)
    };
    let title =
        |label: &str, x, y| control(0, w!("STATIC"), label, x, y, 340, 32, WINDOW_STYLE(0), 1);
    let toggle = |id, label: &str, x, y, width| {
        control(
            id,
            w!("BUTTON"),
            label,
            x,
            y,
            width,
            25,
            WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as _),
            0,
        )
    };
    let number = |id, label: &str, x, y| -> Fallible<()> {
        control(
            0,
            w!("STATIC"),
            label,
            x,
            y + 3,
            252,
            24,
            WINDOW_STYLE(0),
            0,
        )?;
        control(
            id,
            w!("EDIT"),
            "",
            x + 264,
            y,
            80,
            26,
            WS_BORDER | WS_TABSTOP | WINDOW_STYLE(ES_NUMBER as u32),
            0,
        )?;
        Ok(())
    };
    title("Appearance and activity", 24, 18)?;
    number(10, "Robot height in pixels", 24, 60)?;
    for (i, name) in [
        "Sound effects",
        "Request notifications",
        "Quiet idle",
        "Celebrate test passes",
        "Active app badge",
        "Always on top",
        "Local mail alerts",
        "Start with Windows",
    ]
    .iter()
    .enumerate()
    {
        toggle(
            20 + i as i32,
            name,
            24 + (i as i32 % 2) * 176,
            100 + (i as i32 / 2) * 32,
            175,
        )?;
    }
    title("App signals", 24, 245)?;
    for (i, name) in alerts::SOURCES.iter().enumerate() {
        toggle(
            40 + i as i32,
            name,
            24 + (i as i32 % 2) * 176,
            287 + (i as i32 / 2) * 32,
            172,
        )?;
    }
    control(
        0,
        w!("STATIC"),
        "Windows includes low battery alerts.",
        24,
        459,
        352,
        25,
        WINDOW_STYLE(0),
        0,
    )?;
    title("Idle and reminders", 408, 18)?;
    number(11, "Sleep after idle minutes", 408, 60)?;
    number(12, "Hide after idle minutes", 408, 96)?;
    number(13, "Minutes before meetings", 408, 132)?;
    control(
        0,
        w!("STATIC"),
        "Enter 0 to turn a timer off.",
        408,
        168,
        342,
        26,
        WINDOW_STYLE(0),
        0,
    )?;
    title("Health checks", 408, 203)?;
    toggle(28, "Monitor HTTPS endpoints", 408, 242, 340)?;
    number(14, "Seconds between checks", 408, 277)?;
    control(
        0,
        w!("STATIC"),
        "One HTTPS URL per line",
        408,
        312,
        345,
        23,
        WINDOW_STYLE(0),
        0,
    )?;
    let multiline = WS_TABSTOP
        | WS_BORDER
        | WS_VSCROLL
        | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as _);
    let edit = control(
        30,
        w!("EDIT"),
        "",
        408,
        338,
        344,
        75,
        multiline | WS_HSCROLL | WINDOW_STYLE(ES_AUTOHSCROLL as _),
        0,
    )?;
    SendMessageW(
        edit,
        windows::Win32::UI::Controls::EM_SETLIMITTEXT,
        WPARAM(300000),
        LPARAM(0),
    );
    control(
        31,
        w!("EDIT"),
        "",
        408,
        420,
        344,
        65,
        multiline | WINDOW_STYLE(ES_READONLY as _),
        0,
    )?;
    for (id, label, x, width) in [
        (3, "Preview alarm", 24, 152),
        (2, "Cancel", 508, 114),
        (1, "Save", 636, 116),
    ] {
        control(
            id,
            w!("BUTTON"),
            label,
            x,
            506,
            width,
            36,
            WS_TABSTOP | WINDOW_STYLE(if id == 1 { BS_DEFPUSHBUTTON as _ } else { 0 }),
            0,
        )?;
    }
    Ok(panel)
}
pub unsafe fn open(hwnd: HWND) {
    OWNER.set(hwnd);
    let mut h = WINDOW.get();
    if h.is_invalid() {
        match create(false) {
            Ok(v) => h = v,
            Err(e) => {
                MessageBoxW(
                    hwnd,
                    &HSTRING::from(e.to_string()),
                    w!("Settings"),
                    MB_ICONERROR,
                );
                return;
            }
        }
    }
    if !IsWindowVisible(h).as_bool() {
        load()
    }
    let _ = ShowWindow(h, SW_RESTORE);
    let _ = SetForegroundWindow(h);
}
pub unsafe fn smoke() -> Fallible<()> {
    let h = create(true)?;
    load();
    set(30, "https://service.example/health");
    let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
    panel::snapshot(h, "target/settings.png")?;
    set(10, "201");
    if save().is_ok() {
        return Err("Bad height accepted".into());
    }
    set(10, "176");
    set(14, "15");
    check(40, true);
    check(28, true);
    set(30, "http://example.test");
    if save().is_ok() {
        return Err("Non-HTTPS endpoint accepted".into());
    }
    set(30, "https://example.test/status");
    save()?;
    if !accepts("Outlook")
        || STATE.with_borrow(|s| s.prefs.size != 176 || s.enabled || s.health_allowed)
    {
        return Err("Settings round trip failed".into());
    }
    close();
    Ok(())
}
