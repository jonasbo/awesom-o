use super::*;
use std::cell::{Cell, RefCell};
use windows::Win32::{
    Graphics::Gdi::*,
    UI::{Controls::*, Input::KeyboardAndMouse::EnableWindow},
};
const LIST: i32 = 100;
const PAUSE: i32 = 101;
const ALERTS: i32 = 102;
const TEST: i32 = 103;
const MESSAGE: i32 = 104;
const FOLLOW: i32 = 105;
const CELEBRATE: i32 = 106;
const SOURCES: [&str; 2] = ["Codex", "Claude"];
#[derive(Clone, PartialEq, Eq)]
struct Row {
    agent: String,
    session: String,
    project: String,
    activity: String,
    age: String,
    priority: u8,
    stamp: u64,
    window: i64,
    pids: Vec<u32>,
}
thread_local! {
 static PANEL:Cell<HWND>=Cell::new(HWND::default());
 static TESTING:Cell<bool>=const{Cell::new(false)};
 static LISTENING:Cell<bool>=const{Cell::new(false)};
 static ROWS:RefCell<Vec<Row>>=const{RefCell::new(Vec::new())};
 static WAITING:RefCell<Option<(String,String)>>=const{RefCell::new(None)};
 static RECENT:RefCell<Option<(String,String)>>=const{RefCell::new(None)};
 static LAST_UPDATE:Cell<u64>=const{Cell::new(0)};
 static FONTS:Cell<[HFONT;3]>=Cell::new([HFONT::default();3]);
 static BACKGROUND:Cell<HBRUSH>=Cell::new(HBRUSH::default());
}
pub fn init(test: bool, listening: bool) {
    TESTING.set(test);
    LISTENING.set(listening)
}
pub unsafe fn visible() -> bool {
    let h = PANEL.get();
    !h.is_invalid() && IsWindowVisible(h).as_bool()
}
pub unsafe fn dialog(msg: &MSG) -> bool {
    if !visible() {
        return false;
    }
    if msg.message == WM_KEYDOWN && msg.wParam.0 == 27 && GetForegroundWindow() == PANEL.get() {
        let _ = ShowWindow(PANEL.get(), SW_HIDE);
        return true;
    }
    IsDialogMessageW(PANEL.get(), msg).as_bool()
}
pub unsafe fn close() {
    let h = PANEL.get();
    if !h.is_invalid() {
        let _ = DestroyWindow(h);
    }
}
fn rows(board: &board::Board, now: u64) -> Vec<Row> {
    let mut rows: Vec<_> = board
        .rows
        .iter()
        .map(|((source, id), s)| {
            let age = now.saturating_sub(s.updated) / 1000;
            Row {
                agent: source.clone(),
                session: id.clone(),
                project: s.project.clone(),
                activity: if s.child_count() > 0 {
                    format!("{}  +{}", s.detail, s.child_count())
                } else {
                    s.detail.to_owned()
                },
                age: if age >= 60 {
                    format!("{} min", age / 60)
                } else {
                    format!("{age} s")
                },
                priority: s.priority,
                stamp: s.updated,
                window: s.window,
                pids: s.pids.clone(),
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then(b.stamp.cmp(&a.stamp))
            .then(a.session.cmp(&b.session))
            .then(a.agent.cmp(&b.agent))
    });
    rows
}
pub unsafe fn publish(hwnd: HWND, board: &board::Board, now: u64, force: bool) {
    if !force && now.saturating_sub(LAST_UPDATE.get()) < 250 {
        return;
    }
    LAST_UPDATE.set(now);
    let new = rows(board, now);
    let waiting = new
        .first()
        .filter(|r| matches!(r.priority, 85 | 90))
        .map(|r| (r.agent.clone(), r.session.clone()));
    if WAITING.replace(waiting.clone()) != waiting
        && !desktop::paused()
        && desktop::alerts()
        && !TESTING.get()
    {
        if let Some((source, _)) = waiting {
            desktop::balloon(hwnd, &source)
        }
    }
    let old = ROWS.replace(new.clone());
    if visible() && new != old {
        refresh(&old)
    }
}
unsafe fn selected(list: HWND) -> usize {
    SendMessageW(
        list,
        LVM_GETNEXTITEM,
        WPARAM(usize::MAX),
        LPARAM(LVNI_SELECTED as isize),
    )
    .0 as usize
}
unsafe fn refresh(old: &[Row]) {
    let h = PANEL.get();
    let Ok(list) = GetDlgItem(h, LIST) else {
        return;
    };
    let previous = old.get(selected(list));
    let rows = ROWS.with_borrow(Clone::clone);
    SendMessageW(list, WM_SETREDRAW, WPARAM(0), LPARAM(0));
    let mut count = SendMessageW(list, LVM_GETITEMCOUNT, WPARAM(0), LPARAM(0)).0 as usize;
    while count > rows.len() {
        count -= 1;
        SendMessageW(list, LVM_DELETEITEM, WPARAM(count), LPARAM(0));
    }
    for (i, r) in rows.iter().enumerate() {
        let id = r.session.chars().take(6).collect::<String>();
        for (j, text) in [&r.agent, &r.project, &r.activity, &id, &r.age]
            .into_iter()
            .enumerate()
        {
            let mut value: Vec<u16> = text.encode_utf16().chain([0]).collect();
            let mut item = LVITEMW {
                mask: LVIF_TEXT,
                iItem: i as i32,
                iSubItem: j as i32,
                pszText: PWSTR(value.as_mut_ptr()),
                ..Default::default()
            };
            let msg = if i >= count && j == 0 {
                LVM_INSERTITEMW
            } else {
                LVM_SETITEMW
            };
            SendMessageW(list, msg, WPARAM(0), LPARAM(&mut item as *mut _ as isize));
        }
        let sel = previous.is_some_and(|p| p.session == r.session && p.agent == r.agent);
        let mut item = LVITEMW {
            stateMask: LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0),
            state: if sel {
                LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0)
            } else {
                Default::default()
            },
            ..Default::default()
        };
        SendMessageW(
            list,
            LVM_SETITEMSTATE,
            WPARAM(i),
            LPARAM(&mut item as *mut _ as isize),
        );
    }
    SendMessageW(list, WM_SETREDRAW, WPARAM(1), LPARAM(0));
    let _ = InvalidateRect(list, None, true);
    let hint = if !LISTENING.get() {
        "Preview only. Close the other companion and relaunch to listen."
    } else if rows.is_empty() {
        "Listening for local sessions"
    } else {
        "Double-click a session to switch apps"
    };
    let _ = SetDlgItemTextW(h, 107, &HSTRING::from(hint));
}
pub unsafe fn process_name(hwnd: HWND) -> Option<String> {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    let ok = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_WIN32,
        PWSTR(path.as_mut_ptr()),
        &mut len,
    );
    let _ = CloseHandle(handle);
    ok.ok()?;
    let name = String::from_utf16_lossy(&path[..len as usize]);
    Some(
        std::path::Path::new(&name)
            .file_stem()?
            .to_string_lossy()
            .to_ascii_lowercase(),
    )
}
unsafe extern "system" fn find_app(h: HWND, l: LPARAM) -> BOOL {
    if IsWindowVisible(h).as_bool()
        && GetWindow(h, GW_OWNER).is_err()
        && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
    {
        let search = &mut *(l.0 as *mut (String, Vec<HWND>));
        if process_name(h).as_ref() == Some(&search.0) {
            search.1.push(h)
        }
    }
    BOOL(1)
}
/// The session that he talks about, so that a click on him leads there.
pub fn talk_about(session: Option<(String, String)>) {
    RECENT.set(session)
}
unsafe fn focus(source: &str, session: &str) {
    if !matches!(source, "Claude" | "Codex") {
        return;
    }
    let row = ROWS.with_borrow(|rows| {
        rows.iter()
            .find(|r| r.agent == source && r.session == session)
            .cloned()
    });
    if row.is_some_and(|r| place::show(r.window, &r.pids, &r.project)) {
        return;
    }
    let mut search = (source.to_lowercase(), Vec::<HWND>::new());
    let _ = EnumWindows(Some(find_app), LPARAM(&mut search as *mut _ as isize));
    if let [h] = search.1.as_slice() {
        if IsIconic(*h).as_bool() {
            let _ = ShowWindowAsync(*h, SW_RESTORE);
        }
        if SetForegroundWindow(*h).as_bool() {
            return;
        }
    }
    open();
    message(&format!(
        "Switch to the relevant {source} session manually."
    ))
}
pub unsafe fn focus_waiting() -> bool {
    if desktop::paused() {
        return false;
    }
    let waiting = WAITING
        .with_borrow(Clone::clone)
        .or_else(|| RECENT.with_borrow(Clone::clone));
    if let Some((source, session)) = waiting {
        focus(&source, &session);
        companion::request(companion::Request::Seen(source, session));
        true
    } else {
        false
    }
}
unsafe fn message(text: &str) {
    let _ = SetDlgItemTextW(PANEL.get(), MESSAGE, &HSTRING::from(text));
}
pub unsafe fn settings() {
    let h = PANEL.get();
    for (i, source) in SOURCES.iter().enumerate() {
        let status = if TESTING.get() {
            "Off"
        } else {
            setup::Settings::user(source)
                .and_then(|s| s.status())
                .unwrap_or("Check file")
        };
        let id = 200 + i as i32 * 3;
        let label = if i == 0 { "Codex" } else { "Claude Code" };
        let _ = SetDlgItemTextW(h, id, &HSTRING::from(format!("{label}     /     {status}")));
        if let Ok(button) = GetDlgItem(h, id + 1) {
            let _ = EnableWindow(
                button,
                !TESTING.get() && LISTENING.get() && !matches!(status, "Installed" | "Check file"),
            );
        }
        if let Ok(button) = GetDlgItem(h, id + 2) {
            let _ = EnableWindow(
                button,
                !TESTING.get() && matches!(status, "Installed" | "Needs update"),
            );
        }
    }
    for (id, on) in [
        (PAUSE, desktop::paused()),
        (ALERTS, desktop::alerts()),
        (CELEBRATE, desktop::celebrate()),
        (FOLLOW, desktop::follow()),
    ] {
        if let Ok(h) = GetDlgItem(h, id) {
            SendMessageW(h, BM_SETCHECK, WPARAM(on as usize), LPARAM(0));
        }
    }
}
unsafe fn click(id: i32) -> Fallible<()> {
    match id {
        PAUSE => desktop::toggle_pause(),
        ALERTS | CELEBRATE | FOLLOW => desktop::toggle_option(id == ALERTS, id == CELEBRATE),
        TEST => {
            desktop::wake();
            MODE.store(reactions::index("Clap").unwrap(), Ordering::Relaxed);
        }
        201 | 202 | 204 | 205 if !TESTING.get() => {
            let source = SOURCES[((id - 201) / 3) as usize];
            let connect = matches!(id, 201 | 204);
            let cfg = setup::Settings::user(source)?;
            let action = if connect {
                "Connect this executable across projects? Existing AWESOM-O commands will be replaced."
            } else {
                "Remove the Rust companion hooks across projects?"
            };
            let note = format!(
                "{action}\n\n{}\n\nExisting files are backed up before changes.",
                cfg.path.display()
            );
            if MessageBoxW(
                PANEL.get(),
                &HSTRING::from(note),
                w!("AWESOM-O 3000"),
                MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
            ) == IDYES
            {
                cfg.change(connect)?;
                message(if !connect {
                    "Rust hooks removed. Start a new session."
                } else if source == "Codex" {
                    "Review and trust the command in Codex Settings → Hooks or /hooks."
                } else {
                    "Start a new Claude Code session to load its hooks."
                })
            }
        }
        _ => {}
    }
    settings();
    Ok(())
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => {
            let _ = ShowWindow(h, SW_HIDE);
        }
        WM_COMMAND => {
            if let Err(e) = click((w.0 & 65535) as i32) {
                message(&e.to_string())
            }
        }
        WM_NOTIFY if l.0 != 0 => {
            let info = *(l.0 as *const NMHDR);
            if info.idFrom == LIST as usize && info.code == NM_CUSTOMDRAW {
                let custom = &mut *(l.0 as *mut NMLVCUSTOMDRAW);
                if custom.nmcd.dwDrawStage == CDDS_PREPAINT {
                    return LRESULT(CDRF_NOTIFYITEMDRAW as isize);
                }
                if custom.nmcd.dwDrawStage == CDDS_ITEMPREPAINT {
                    let rank = ROWS
                        .with_borrow(|rows| rows.get(custom.nmcd.dwItemSpec).map(|r| r.priority));
                    custom.clrText = COLORREF(match rank {
                        Some(85 | 90) => 0x0007459e,
                        Some(0) => 0x00707070,
                        Some(100) => 0x002222b2,
                        _ => 0x0050581d,
                    });
                    if matches!(rank, Some(85 | 90)) {
                        custom.clrTextBk = COLORREF(0x00d7f0ff)
                    }
                    return LRESULT(CDRF_NEWFONT as isize);
                }
            }
            if info.idFrom == LIST as usize && matches!(info.code, NM_DBLCLK | NM_RETURN) {
                let row = ROWS.with_borrow(|rows| rows.get(selected(info.hwndFrom)).cloned());
                if let Some(row) = row {
                    focus(&row.agent, &row.session)
                }
            }
        }
        WM_CTLCOLORSTATIC => {
            let dc = HDC(w.0 as _);
            let _ = SetTextColor(dc, COLORREF(0x00383b20));
            let _ = SetBkMode(dc, TRANSPARENT);
            return LRESULT(BACKGROUND.get().0 as isize);
        }
        WM_DESTROY => {
            for font in FONTS.take() {
                let _ = DeleteObject(font);
            }
            PANEL.set(HWND::default());
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}
unsafe fn create() -> Fallible<HWND> {
    let instance: HINSTANCE = GetModuleHandleW(None)?.into();
    let class = w!("AwesomoRustActivity");
    let _ = InitCommonControlsEx(&INITCOMMONCONTROLSEX {
        dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_LISTVIEW_CLASSES,
    });
    let bg = CreateSolidBrush(COLORREF(0x00eff6f6));
    BACKGROUND.set(bg);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class,
        hIcon: desktop::app_icon(),
        hbrBackground: bg,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(Error::from_win32().into());
    }
    let test = TESTING.get();
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let mut r = RECT {
        left: 0,
        top: 0,
        right: 754,
        bottom: 562,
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
        w!("AWESOM-O 3000   /   Agent activity"),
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
    PANEL.set(panel);
    let fonts = [(-16, 400), (-27, 700), (-16, 600)].map(|(size, weight)| {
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
    let label = |id, text: &str, x, y, width, height, font| {
        control(
            id,
            w!("STATIC"),
            text,
            x,
            y,
            width,
            height,
            WINDOW_STYLE(0),
            font,
        )
    };
    let button = |id, text: &str, x, y, width, check| {
        control(
            id,
            w!("BUTTON"),
            text,
            x,
            y,
            width,
            34,
            WS_TABSTOP | WINDOW_STYLE(if check { BS_AUTOCHECKBOX as u32 } else { 0 }),
            0,
        )
    };
    label(108, "Agent activity", 25, 17, 410, 40, 1)?;
    button(PAUSE, "Pause reactions", 551, 19, 175, true)?;
    label(107, "Local sessions", 27, 64, 697, 25, 0)?;
    let list = control(
        LIST,
        WC_LISTVIEWW,
        "",
        26,
        94,
        702,
        183,
        WS_TABSTOP
            | WS_BORDER
            | WINDOW_STYLE(LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | LVS_NOSORTHEADER),
        0,
    )?;
    SendMessageW(
        list,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        WPARAM(0),
        LPARAM((LVS_EX_DOUBLEBUFFER | LVS_EX_FULLROWSELECT) as isize),
    );
    for (i, (name, width)) in [
        ("Agent", 90),
        ("Project", 167),
        ("Activity", 232),
        ("Session", 99),
        ("Updated", 90),
    ]
    .into_iter()
    .enumerate()
    {
        let mut text: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let mut col = LVCOLUMNW {
            mask: LVCF_WIDTH | LVCF_TEXT,
            cx: width,
            pszText: PWSTR(text.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(
            list,
            LVM_INSERTCOLUMNW,
            WPARAM(i),
            LPARAM(&mut col as *mut _ as isize),
        );
    }
    label(109, "Connections across projects", 26, 295, 430, 23, 2)?;
    for i in 0..2 {
        let id = 200 + i * 3;
        let y = 328 + i * 43;
        label(id, "", 26, y + 6, 333, 27, 0)?;
        button(id + 1, "Connect", 362, y, 148, false)?;
        button(id + 2, "Remove Rust hooks", 523, y, 205, false)?;
    }
    button(ALERTS, "Notify me about input requests", 26, 418, 330, true)?;
    button(CELEBRATE, "Celebrate successful tests", 26, 453, 315, true)?;
    button(FOLLOW, "Show active app badge", 363, 453, 298, true)?;
    button(TEST, "Test animation", 523, 418, 205, false)?;
    label(
        MESSAGE,
        "Approvals stay in the agent app. Review new Codex commands in Settings → Hooks or /hooks.",
        26,
        501,
        699,
        55,
        0,
    )?;
    Ok(panel)
}
pub unsafe fn open() {
    let h = if PANEL.get().is_invalid() {
        match create() {
            Ok(h) => h,
            Err(e) => {
                MessageBoxW(
                    None,
                    &HSTRING::from(e.to_string()),
                    w!("Could not open agent activity"),
                    MB_ICONERROR,
                );
                return;
            }
        }
    } else {
        PANEL.get()
    };
    settings();
    refresh(&[]);
    let _ = ShowWindow(
        h,
        if TESTING.get() {
            SW_SHOWNOACTIVATE
        } else {
            SW_RESTORE
        },
    );
    if !TESTING.get() {
        let _ = SetForegroundWindow(h);
    }
}

// Render only the isolated panel window into a DIB for layout checks.
pub unsafe fn snapshot(h: HWND, path: &str) -> Fallible<()> {
    let mut rect = RECT::default();
    GetWindowRect(h, &mut rect)?;
    let (w, height) = (rect.right - rect.left, rect.bottom - rect.top);
    let dc = CreateCompatibleDC(None);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let dib = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
    let old = SelectObject(dc, dib);
    SendMessageW(
        h,
        WM_PRINT,
        WPARAM(dc.0 as usize),
        LPARAM((PRF_CLIENT | PRF_CHILDREN | PRF_ERASEBKGND | PRF_NONCLIENT) as isize),
    );
    let _ = GdiFlush();
    let mut data =
        std::slice::from_raw_parts(bits as *const u8, (w * height * 4) as usize).to_vec();
    let _ = SelectObject(dc, old);
    let _ = DeleteObject(dib);
    let _ = DeleteDC(dc);
    for p in data.chunks_exact_mut(4) {
        p.swap(0, 2);
        p[3] = 255
    }
    std::fs::create_dir_all("target")?;
    let mut png = png::Encoder::new(std::fs::File::create(path)?, w as u32, height as u32);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(&data)?;
    Ok(())
}
pub unsafe fn smoke() -> Fallible<()> {
    init(true, true);
    let mut board = board::Board::default();
    let example =
        |source: &str, session: &str, project: &str, kind: &str, activity: &str| hooks::Event {
            source: source.into(),
            session: session.into(),
            project: project.into(),
            kind: kind.into(),
            activity: activity.into(),
            stamp: 1,
            ..Default::default()
        };
    board.accept(
        example("Codex", "EA6B1F", "desktop", "PreToolUse", "Testing"),
        1500,
    );
    board.accept(
        example("Claude", "1D1AC8", "workshop", "PermissionRequest", ""),
        2000,
    );
    board.accept(
        example("Codex", "756FA6", "launcher", "PreToolUse", "Editing"),
        500,
    );
    publish(HWND::default(), &board, 4200, true);
    let h = create()?;
    open();
    let list = GetDlgItem(h, LIST)?;
    if SendMessageW(list, LVM_GETITEMCOUNT, WPARAM(0), LPARAM(0)).0 != 3 {
        return Err("Session count mismatch".into());
    }
    let mut buf = [0u16; 96];
    let mut item = LVITEMW {
        iSubItem: 2,
        pszText: PWSTR(buf.as_mut_ptr()),
        cchTextMax: 96,
        ..Default::default()
    };
    let len = SendMessageW(
        list,
        LVM_GETITEMTEXTW,
        WPARAM(0),
        LPARAM(&mut item as *mut _ as isize),
    )
    .0;
    if len < 1 || String::from_utf16_lossy(&buf[..len as usize]) != "Approval requested" {
        return Err("Priority or activity column mismatch".into());
    }
    snapshot(h, "target/panel.png")?;
    desktop::settings::smoke()?;
    for id in [PAUSE, ALERTS, FOLLOW, CELEBRATE] {
        let current = || match id {
            PAUSE => desktop::paused(),
            ALERTS => desktop::alerts(),
            FOLLOW => desktop::follow(),
            _ => desktop::celebrate(),
        };
        let before = current();
        SendMessageW(GetDlgItem(h, id)?, BM_CLICK, WPARAM(0), LPARAM(0));
        if before == current() {
            return Err(format!("Button {id} failed").into());
        }
        click(id)?;
    }
    let _ = board.top(500000);
    let _ = board.top(800000);
    publish(HWND::default(), &board, 800000, true);
    if SendMessageW(list, LVM_GETITEMCOUNT, WPARAM(0), LPARAM(0)).0 != 0 {
        return Err("Expired sessions remain".into());
    }
    close();
    Ok(())
}

#[derive(Default)]
pub struct Badge {
    next: u64,
    window: HWND,
    passive: &'static str,
}
impl Badge {
    pub unsafe fn current(&mut self, active: &str, now: u64) -> &'static str {
        if desktop::paused() {
            return "";
        }
        match active {
            "Codex" => return "Codex",
            "Claude" => return "Claude",
            s if crate::alerts::source(s).is_some() => return crate::alerts::source(s).unwrap(),
            _ => {}
        }
        if !desktop::follow() {
            return "";
        }
        if now >= self.next {
            self.next = now + 1000;
            let hwnd = GetForegroundWindow();
            if hwnd != self.window {
                self.window = hwnd;
                self.passive = match process_name(hwnd).as_deref() {
                    Some("excel") => "Excel",
                    Some("devenv") => "VisualStudio",
                    Some("code") => "VSCode",
                    Some("chrome" | "msedge" | "firefox") => "Browser",
                    Some("ms-teams") => "Teams",
                    Some("outlook" | "olk") => "Outlook",
                    _ => "",
                };
            }
        }
        self.passive
    }
}
