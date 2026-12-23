//! Questions for him, which the Claude CLI answers.
use crate::{desktop, Fallible};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    io::{Read, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::EM_SETLIMITTEXT, Input::KeyboardAndMouse::SetFocus, WindowsAndMessaging::*,
        },
    },
};
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TIMEOUT: Duration = Duration::from_secs(90);
/// He remembers this many exchanges, and forgets them after a silence.
const EXCHANGES: usize = 3;
const SILENCE: u64 = 15 * 60_000;
const LONGEST: usize = 500;

pub type Answer = std::result::Result<String, String>;

fn clip(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.into();
    }
    let cut: String = text.chars().take(most - 1).collect();
    format!("{}…", cut.trim_end())
}
/// The last part of the conversation. Every question is a new call that carries only this.
#[derive(Default)]
pub struct Talk {
    past: Vec<(String, String)>,
    last: u64,
}
impl Talk {
    pub fn prompt(&mut self, question: &str, now: u64) -> String {
        if now >= self.last + SILENCE {
            self.past.clear()
        }
        let mut text = String::new();
        if !self.past.is_empty() {
            text.push_str("Earlier in this conversation:\n");
            for (q, a) in &self.past {
                text.push_str(&format!("User: {q}\nYou: {a}\n"))
            }
            text.push_str("\nNow answer this:\n")
        }
        text + &clip(question, LONGEST)
    }
    pub fn remember(&mut self, question: &str, answer: &str, now: u64) {
        self.past
            .push((clip(question, LONGEST), clip(answer, LONGEST)));
        if self.past.len() > EXCHANGES {
            self.past.remove(0);
        }
        self.last = now
    }
}
/// It goes over the command line, also through a batch file, so no quotes or line breaks.
fn role(robot: bool, date: &str, clock: u32) -> String {
    format!(
        "You are AWESOM-O 3000, {}. The user asks you a question and reads your answer in a small speech bubble. Answer in the language of the question, in at most 50 words of plain text without Markdown, lists or links. Search the web only if the answer depends on recent facts. You cannot see or change anything on this computer. It is now {date} {:02}:{:02} local time.",
        if robot {
            "a clumsy cardboard robot with dry humor who lives on the desktop of the user. Be correct first and funny second"
        } else {
            "a helpful desktop companion. Be brief and factual"
        },
        clock / 60,
        clock % 60
    )
}
fn program() -> Option<PathBuf> {
    let home = |name: &str, path: &str| std::env::var_os(name).map(|p| PathBuf::from(p).join(path));
    let native = home("USERPROFILE", r".local\bin");
    let npm = home("APPDATA", "npm");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let folders: Vec<_> = native
        .into_iter()
        .chain(std::env::split_paths(&path))
        .chain(npm)
        .filter(|p| p.is_absolute())
        .collect();
    ["claude.exe", "claude.cmd"]
        .iter()
        .flat_map(|name| folders.iter().map(move |f| f.join(name)))
        .find(|p| p.is_file())
}
fn run(program: &Path, role: &str, prompt: &str) -> Answer {
    let mut command = Command::new(program);
    // Safe mode leaves out hooks, plugins, skills, memory and CLAUDE.md, but keeps the sign-in.
    // So the request stays small, and his own hooks do not report this call to him.
    command
        .args(["-p", "--safe-mode", "--strict-mcp-config"])
        .args(["--no-session-persistence", "--output-format", "json"])
        .args(["--model", "sonnet", "--max-turns", "4"])
        .args(["--tools", "WebSearch", "--allowedTools", "WebSearch"])
        .args(["--system-prompt", role])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);
    if let Some(folder) = desktop::folder().filter(|f| f.is_dir()) {
        command.current_dir(folder);
    }
    let broken = |_| "I could not start Claude Code.".to_string();
    let mut child = command.spawn().map_err(broken)?;
    let mut input = child.stdin.take().unwrap();
    let _ = input.write_all(prompt.as_bytes());
    drop(input);
    let listen = |mut pipe: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut data = vec![];
            let _ = pipe.read_to_end(&mut data);
            data
        })
    };
    let out = listen(Box::new(child.stdout.take().unwrap()));
    let err = listen(Box::new(child.stderr.take().unwrap()));
    let end = Instant::now() + TIMEOUT;
    while child.try_wait().map_err(broken)?.is_none() {
        if Instant::now() >= end {
            let _ = child.kill();
            return Err("Claude took too long to answer.".into());
        }
        thread::sleep(Duration::from_millis(50))
    }
    parse(
        &out.join().unwrap_or_default(),
        &String::from_utf8_lossy(&err.join().unwrap_or_default()),
    )
}
fn parse(out: &[u8], err: &str) -> Answer {
    let Ok(v) = serde_json::from_slice::<Value>(out) else {
        return Err(if err.contains("unknown option") {
            "Claude Code is too old for this. Run claude update.".into()
        } else {
            format!("Claude Code failed. {}", clip(err.trim(), 150))
        });
    };
    let text = v["result"].as_str().unwrap_or_default().trim();
    if v["is_error"] == true || text.is_empty() {
        return Err(if text.is_empty() {
            "Claude found no answer.".into()
        } else {
            format!("Claude Code says: {}", clip(text, 200))
        });
    }
    Ok(clip(&text.replace("**", "").replace('`', ""), LONGEST))
}
pub fn ask(prompt: String, robot: bool, date: &str, clock: u32) -> Receiver<Answer> {
    let (tx, rx) = mpsc::channel();
    let role = role(robot, date, clock);
    thread::spawn(move || {
        tx.send(match program() {
            Some(program) => run(&program, &role, &prompt),
            None => Err("I need Claude Code for that, and I cannot find it on this PC.".into()),
        })
    });
    rx
}

const WIDTH: i32 = 360;
const LINE: i32 = 26;
thread_local! {
    static WINDOW: Cell<HWND> = Cell::new(HWND::default());
    static EDIT: Cell<HWND> = Cell::new(HWND::default());
    static UNSEEN: RefCell<Option<bool>> = const { RefCell::new(None) };
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => {
            let _ = ShowWindow(h, SW_HIDE);
        }
        WM_ACTIVATE if w.0 as u32 & 0xffff == WA_INACTIVE => {
            let _ = ShowWindow(h, SW_HIDE);
        }
        WM_SETFOCUS => {
            let _ = SetFocus(EDIT.get());
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    LRESULT(0)
}
unsafe fn create() -> Fallible<HWND> {
    let instance: HINSTANCE = GetModuleHandleW(None)?.into();
    let class = w!("AwesomoAsk");
    RegisterClassW(&WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: class,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as usize as _),
        ..Default::default()
    });
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
    let mut r = RECT {
        right: WIDTH,
        bottom: LINE + 16,
        ..Default::default()
    };
    AdjustWindowRectEx(&mut r, style, false, WS_EX_TOOLWINDOW)?;
    let window = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        class,
        w!("Ask AWESOM-O, then press Enter"),
        style,
        0,
        0,
        r.right - r.left,
        r.bottom - r.top,
        None,
        None,
        instance,
        None,
    )?;
    let edit = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        w!("EDIT"),
        None,
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        10,
        8,
        WIDTH - 20,
        LINE,
        window,
        None,
        instance,
        None,
    )?;
    // It lives as long as the program.
    let font = CreateFontW(-17, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI"));
    SendMessageW(edit, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    SendMessageW(edit, EM_SETLIMITTEXT, WPARAM(LONGEST), LPARAM(0));
    WINDOW.set(window);
    EDIT.set(edit);
    Ok(window)
}
/// Beside the robot, so that it does not cover his answer.
fn spot(robot: RECT, area: RECT, w: i32, h: i32) -> (i32, i32) {
    let k = (robot.right - robot.left) as f32 / 452.;
    let center = (robot.left + robot.right) / 2;
    let side = (84. * k) as i32;
    let x = if center - side - w >= area.left {
        center - side - w
    } else {
        center + side
    };
    let y = robot.top + (190. * k) as i32;
    (
        x.min(area.right - w).max(area.left),
        y.min(area.bottom - h).max(area.top),
    )
}
/// Opens the box for a question.
pub unsafe fn open(robot: HWND) -> Fallible<()> {
    let window = if WINDOW.get().is_invalid() {
        create()?
    } else {
        WINDOW.get()
    };
    UNSEEN.with_borrow_mut(|done| desktop::veil(window, done));
    let (mut r, mut own) = (RECT::default(), RECT::default());
    GetWindowRect(robot, &mut r)?;
    GetWindowRect(window, &mut own)?;
    let mut m = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    GetMonitorInfoW(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST), &mut m).ok()?;
    let (x, y) = spot(r, m.rcWork, own.right - own.left, own.bottom - own.top);
    SetWindowPos(
        window,
        HWND_TOPMOST,
        x,
        y,
        0,
        0,
        SWP_NOSIZE | SWP_SHOWWINDOW,
    )?;
    let _ = SetForegroundWindow(window);
    let _ = SetFocus(EDIT.get());
    Ok(())
}
/// Enter asks and Escape closes.
pub unsafe fn dialog(msg: &MSG) -> bool {
    if msg.message != WM_KEYDOWN || msg.hwnd.is_invalid() || msg.hwnd != EDIT.get() {
        return false;
    }
    match msg.wParam.0 {
        13 => {
            let mut text = vec![0u16; LONGEST + 1];
            let len = GetWindowTextW(EDIT.get(), &mut text) as usize;
            let question = String::from_utf16_lossy(&text[..len]).trim().to_string();
            if question.is_empty() {
                return true;
            }
            let _ = SetWindowTextW(EDIT.get(), None);
            crate::companion::request(crate::companion::Request::Ask(question));
        }
        27 => {}
        _ => return false,
    }
    let _ = ShowWindow(WINDOW.get(), SW_HIDE);
    true
}
/// Types a question into the box without the keyboard.
pub unsafe fn smoke(robot: HWND) -> Fallible<()> {
    open(robot)?;
    if !IsWindowVisible(WINDOW.get()).as_bool() {
        return Err("The question box did not open".into());
    }
    SetWindowTextW(EDIT.get(), w!("  Are you a robot? "))?;
    let enter = MSG {
        hwnd: EDIT.get(),
        message: WM_KEYDOWN,
        wParam: WPARAM(13),
        ..Default::default()
    };
    if !dialog(&enter)
        || IsWindowVisible(WINDOW.get()).as_bool()
        || GetWindowTextLengthW(EDIT.get()) != 0
        || !crate::companion::requested()
    {
        return Err("The question did not arrive".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_conversation_stays_small() {
        let mut talk = Talk::default();
        assert_eq!(talk.prompt("Hi", 0), "Hi");
        for i in 0..50 {
            talk.remember(&format!("question {i}"), &"word ".repeat(1000), 1000)
        }
        let text = talk.prompt(&"x".repeat(9000), 2000);
        assert!(text.contains("question 49") && text.contains("question 47"));
        assert!(!text.contains("question 46"));
        assert!(text.chars().count() < (EXCHANGES * 2 + 1) * (LONGEST + 20));
        assert_eq!(talk.prompt("Later", 1000 + SILENCE), "Later");
    }
    #[test]
    fn reads_results() {
        let ok = br#"{"subtype":"success","is_error":false,"result":"**Brussels**, `beep`."}"#;
        assert_eq!(parse(ok, ""), Ok("Brussels, beep.".into()));
        let error = br#"{"subtype":"success","is_error":true,"result":"Not logged in"}"#;
        assert_eq!(
            parse(error, ""),
            Err("Claude Code says: Not logged in".into())
        );
        assert!(parse(br#"{"subtype":"error_max_turns"}"#, "").is_err());
        assert!(parse(b"", "error: unknown option '--safe-mode'")
            .unwrap_err()
            .contains("claude update"));
    }
    #[test]
    fn asks_through_a_batch_file() {
        // The npm version of Claude Code is one, which makes the quoting harder.
        let dir = std::env::temp_dir().join(format!("awesomo ask {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("claude.cmd");
        std::fs::write(dir.join("out.json"), r#"{"is_error":false,"result":"Oké"}"#).unwrap();
        std::fs::write(
            &file,
            "@echo off\r\nfindstr \"^\" > \"%~dp0in.txt\"\r\necho %* > \"%~dp0args.txt\"\r\ntype \"%~dp0out.json\"\r\n",
        )
        .unwrap();
        let prompt = "Earlier\nWhat is \"100%\" & echo é?\n";
        let role = role(true, "2026-12-23", 605);
        assert_eq!(run(&file, &role, prompt), Ok("Oké".into()));
        let input = std::fs::read_to_string(dir.join("in.txt")).unwrap();
        let args = std::fs::read_to_string(dir.join("args.txt")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(input.replace('\r', "").trim(), prompt.trim());
        assert!(args.contains(&role) && args.contains("10:05"), "{args}");
    }
    #[test]
    fn the_box_stays_on_the_screen() {
        let area = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        for x in [-150, 700, 1600] {
            for y in [-60, 400, 800] {
                let robot = RECT {
                    left: x,
                    top: y,
                    right: x + 452,
                    bottom: y + 288,
                };
                let (x, y) = spot(robot, area, 370, 70);
                assert!((0..=1550).contains(&x) && (0..=970).contains(&y));
            }
        }
    }
}
