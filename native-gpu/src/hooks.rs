use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    ptr::null_mut,
    time::{Duration, Instant, SystemTime},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, *},
    Storage::FileSystem::*,
    System::{Pipes::*, RemoteDesktop::*, Threading::*},
};

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Event {
    #[serde(default)]
    pub starts: Option<Vec<i64>>,
    /// Percent used and the reset in Unix seconds, for the 5-hour and the weekly limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<[(f64, u64); 2]>,
    /// The terminal window and the parent processes of the agent.
    #[serde(default)]
    pub window: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pids: Vec<u32>,
    pub source: String,
    #[serde(default, deserialize_with = "nullable")]
    pub session: String,
    #[serde(default, deserialize_with = "nullable")]
    pub project: String,
    pub kind: String,
    #[serde(default, deserialize_with = "nullable")]
    pub activity: String,
    #[serde(default, deserialize_with = "nullable")]
    pub tool: String,
    #[serde(default, deserialize_with = "nullable")]
    pub turn: String,
    #[serde(default, deserialize_with = "nullable")]
    pub child: String,
    pub stamp: i64,
}
fn nullable<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}
fn id(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    Sha256::digest(s.as_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect()
}
pub fn events(source: &str) -> Vec<&'static str> {
    let mut names:Vec<_>="SessionStart SessionEnd UserPromptSubmit PreToolUse PermissionRequest PostToolUse SubagentStart SubagentStop PreCompact PostCompact Stop".split_whitespace().collect();
    match source {
        "Claude" => names.extend([
            "Notification",
            "PostToolUseFailure",
            "StopFailure",
            "PermissionDenied",
        ]),
        "Codex" => names.push("Interrupt"),
        _ => names.clear(),
    }
    names
}
fn classify(tool: &str, cmd: &str) -> &'static str {
    match tool.to_lowercase().as_str() {
        "askuserquestion" | "request_user_input" | "exitplanmode" => "Input",
        "apply_patch" | "edit" | "write" | "multiedit" | "notebookedit" => "Editing",
        n if n.contains("download") => "Downloading",
        n if n == "webfetch"
            || n == "websearch"
            || n.contains("web__run")
            || n.contains("browser") =>
        {
            "Research"
        }
        n if n == "grep" || n == "glob" || n.contains("search") => "Searching",
        n if n == "read" || n.contains("read_file") => "Reading",
        "agent" | "task" | "spawn_agent" => "Delegating",
        "bash" | "powershell" | "exec_command" | "shell_command" | "shell" => {
            let text = cmd
                .chars()
                .take(1024)
                .collect::<String>()
                .trim_start()
                .to_lowercase();
            for (pattern, activity) in [
                (r"\b(debugger|gdb|lldb|debugpy)\b|^debug\b", "Debugging"),
                (
                    r"^(curl|wget|invoke-webrequest|start-bitstransfer)\b",
                    "Downloading",
                ),
                (r"^(rg|grep|find|select-string|git grep)\b", "Searching"),
                (r"^(git (merge|rebase)|npm link|dotnet add)\b", "Wiring"),
                (r"^(git (apply|cherry-pick)|patch)\b", "Welding"),
                (
                    r"\b(test|pytest|unittest|jest|vitest|mocha|test\.cjs|test\.js|invoke-pester)\b",
                    "Testing",
                ),
                (r"\b(build|msbuild|compile|make|cmake|csc)\b", "Building"),
                (
                    r"^(cat|ls|dir|type|get-content|get-childitem|git (diff|show|log|status))\b",
                    "Reading",
                ),
                (
                    r"^(set-content|add-content|apply_patch|out-file)\b",
                    "Editing",
                ),
            ] {
                if regex::Regex::new(pattern).unwrap().is_match(&text) {
                    return activity;
                }
            }
            "Command"
        }
        _ => "Tool",
    }
}
pub fn normalize(source: &str, input: &[u8], stamp: i64) -> Option<Event> {
    let v = crate::setup::parse(input).ok()?;
    let text = |key: &str| v[key].as_str().unwrap_or_default();
    let mut kind = text("hook_event_name");
    if !events(source).contains(&kind) || text("session_id").is_empty() {
        return None;
    }
    let mut activity = "";
    match kind {
        "Notification" => {
            kind = match text("notification_type") {
                "permission_prompt" => "PermissionRequest",
                "elicitation_dialog" => "Input",
                _ => return None,
            }
        }
        "PreToolUse" => {
            let a = &v["tool_input"];
            activity = classify(
                text("tool_name"),
                a["command"]
                    .as_str()
                    .or_else(|| a["cmd"].as_str())
                    .unwrap_or_default(),
            );
        }
        "PostToolUse" => {
            let r = &v["tool_response"];
            let field = |a: &str, b: &str| if r[a].is_null() { &r[b] } else { &r[a] };
            let code = field("exit_code", "exitCode");
            if let Ok(n) = code
                .as_str()
                .unwrap_or(&code.to_string())
                .trim()
                .parse::<i32>()
            {
                if n == 0 {
                    activity = "Passed"
                } else {
                    kind = "PostToolUseFailure"
                }
            } else if source == "Claude"
                && r["interrupted"] == false
                && r["backgroundTaskId"].is_null()
            {
                // Claude Code reports a failed command as another event, without an exit code.
                activity = "Passed"
            }
            let error = field("is_error", "isError");
            if error == true
                || error
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case("true"))
            {
                kind = "PostToolUseFailure"
            }
        }
        _ => {}
    }
    let base = text("cwd")
        .trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()?;
    let project = regex::Regex::new(r"[^\w. ()-]")
        .unwrap()
        .replace_all(base, "_")
        .chars()
        .take(45)
        .collect();
    Some(Event {
        source: source.into(),
        session: id(text("session_id")),
        project,
        kind: kind.into(),
        activity: activity.into(),
        tool: id(text("tool_use_id")),
        turn: id(text("turn_id")),
        child: id(text("agent_id")),
        stamp,
        ..Default::default()
    })
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn identity(test: bool) -> Option<(String, String)> {
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut data = [0usize; 128];
        let mut len = 0;
        let ok = GetTokenInformation(
            token,
            TokenUser,
            data.as_mut_ptr().cast(),
            std::mem::size_of_val(&data) as u32,
            &mut len,
        );
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let mut ptr = null_mut();
        if ConvertSidToStringSidW((*(data.as_ptr() as *const TOKEN_USER)).User.Sid, &mut ptr) == 0 {
            return None;
        }
        let mut n = 0;
        while *ptr.add(n) != 0 {
            n += 1
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n));
        LocalFree(ptr.cast());
        let mut session = 0;
        if ProcessIdToSessionId(GetCurrentProcessId(), &mut session) == 0 {
            return None;
        }
        let suffix = if test { ".test" } else { "" };
        Some((
            format!(r"\\.\pipe\Awesomo3000.v1.{sid}.{session}{suffix}"),
            sid,
        ))
    }
}
fn send(name: &str, data: &[u8]) -> io::Result<()> {
    let end = Instant::now() + Duration::from_millis(65);
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .security_qos_flags(SECURITY_IDENTIFICATION)
            .open(name)
        {
            Ok(mut f) => {
                return f.write_all(data);
            }
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) && Instant::now() < end => {
                std::thread::sleep(Duration::from_millis(3))
            }
            Err(e) => return Err(e),
        }
    }
}
pub fn utc() -> i64 {
    let ticks = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        / 100
        + 621355968000000000;
    ticks as i64
}
/// .NET ticks to Unix seconds.
pub fn unix(ticks: i64) -> u64 {
    ((ticks - 621355968000000000) / 10_000_000).max(0) as u64
}
pub fn signal(event: Event, test: bool) -> crate::Fallible<()> {
    let (name, _) = identity(test).ok_or_else(io::Error::last_os_error)?;
    let data = serde_json::to_vec(&event)?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(send(&name, &data));
    });
    rx.recv_timeout(Duration::from_millis(300))??;
    Ok(())
}
pub fn observe(source: &str, test: bool) {
    let ticks = utc();
    if source == "Codex" {
        let _ = std::io::stdout().write_all(b"{}");
        let _ = std::io::stdout().flush();
    }
    let mut input = Vec::new();
    let mut stdin = std::io::stdin().lock();
    if stdin.by_ref().take(8388609).read_to_end(&mut input).is_ok() && input.len() <= 8388608 {
        if let Some((name, _)) = identity(test) {
            if let Some(mut event) = normalize(source, &input, ticks as i64) {
                if matches!(
                    event.kind.as_str(),
                    "SessionStart" | "UserPromptSubmit" | "PermissionRequest" | "Input" | "Stop"
                ) || event.activity == "Input"
                {
                    (event.window, event.pids) = crate::place::locate()
                }
                if let Ok(data) = serde_json::to_vec(&event) {
                    let worker = std::thread::spawn(move || send(&name, &data));
                    let end = Instant::now() + Duration::from_millis(265);
                    while !worker.is_finished() && Instant::now() < end {
                        std::thread::sleep(Duration::from_millis(1))
                    }
                }
            }
        }
    } else {
        let _ = std::io::copy(&mut stdin, &mut std::io::sink());
    }
}
/// The status line of Claude Code. Its input has the usage limits, which no hook receives.
pub fn status_line(test: bool) {
    let mut input = Vec::new();
    let stdin = std::io::stdin().lock();
    if stdin.take(1048576).read_to_end(&mut input).is_err() {
        return;
    }
    let Some(limits) = serde_json::from_slice(&input).ok().and_then(|v| limits(&v)) else {
        return;
    };
    let text: Vec<_> = [("5h", limits[0]), ("week", limits[1])]
        .iter()
        .filter(|(_, l)| l.1 > 0)
        .map(|(name, l)| format!("{name} {:.0}%", l.0))
        .collect();
    println!("{}", text.join(" · "));
    let _ = signal(
        Event {
            source: "Claude".into(),
            kind: "Limits".into(),
            limits: Some(limits),
            stamp: utc(),
            ..Default::default()
        },
        test,
    );
}
fn limits(v: &serde_json::Value) -> Option<[(f64, u64); 2]> {
    let all = ["five_hour", "seven_day"].map(|name| {
        let w = &v["rate_limits"][name];
        w["used_percentage"]
            .as_f64()
            .zip(w["resets_at"].as_u64())
            .unwrap_or_default()
    });
    all.iter().any(|l| l.1 > 0).then_some(all)
}

use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    sync::mpsc::{self, Receiver},
};

fn pipe(name: &str, sid: &str, first: bool) -> io::Result<OwnedHandle> {
    unsafe {
        let mut sd = null_mut();
        let acl = wide(&format!("D:P(A;;GA;;;{sid})"));
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            acl.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let flags = PIPE_ACCESS_INBOUND
            | if first {
                FILE_FLAG_FIRST_PIPE_INSTANCE
            } else {
                0
            };
        let handle = CreateNamedPipeW(
            wide(name).as_ptr(),
            flags,
            PIPE_REJECT_REMOTE_CLIENTS | PIPE_TYPE_BYTE,
            4,
            4096,
            4096,
            0,
            &sa,
        );
        let err = io::Error::last_os_error();
        LocalFree(sd);
        if handle == INVALID_HANDLE_VALUE {
            // Windows reports a taken name this way once all four instances exist.
            if first && err.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            return Err(err);
        }
        Ok(OwnedHandle::from_raw_handle(handle))
    }
}
fn receive(pipe: &OwnedHandle) -> Option<Event> {
    unsafe {
        let h = pipe.as_raw_handle();
        if ConnectNamedPipe(h, null_mut()) == 0
            && !matches!(GetLastError(), ERROR_PIPE_CONNECTED | ERROR_NO_DATA)
        {
            return None;
        }
        let mut bytes = [0u8; 4096];
        let mut len = 0;
        let deadline = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < deadline && len < bytes.len() {
            let mut available = 0;
            if PeekNamedPipe(h, null_mut(), 0, null_mut(), &mut available, null_mut()) == 0 {
                return if GetLastError() == ERROR_BROKEN_PIPE {
                    serde_json::from_slice(&bytes[..len]).ok()
                } else {
                    None
                };
            }
            if available == 0 {
                std::thread::sleep(Duration::from_millis(3));
                continue;
            }
            let mut read = 0;
            if ReadFile(
                h,
                bytes[len..].as_mut_ptr(),
                available.min((bytes.len() - len) as u32),
                &mut read,
                null_mut(),
            ) == 0
            {
                return None;
            }
            len += read as usize;
        }
        None
    }
}
pub fn listen(test: bool) -> io::Result<Receiver<Event>> {
    let (name, sid) = identity(test).ok_or_else(io::Error::last_os_error)?;
    let slots = (0..4)
        .map(|i| pipe(&name, &sid, i == 0))
        .collect::<io::Result<Vec<_>>>()?;
    let (tx, rx) = mpsc::sync_channel(256);
    let ui = unsafe { GetCurrentThreadId() };
    for slot in slots {
        let tx = tx.clone();
        std::thread::spawn(move || loop {
            let event = receive(&slot);
            unsafe {
                DisconnectNamedPipe(slot.as_raw_handle());
            }
            if let Some(e) = event {
                match tx.try_send(e) {
                    Err(mpsc::TrySendError::Disconnected(_)) => break,
                    Ok(()) => unsafe {
                        let _ = windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                            ui,
                            windows::Win32::UI::WindowsAndMessaging::WM_NULL,
                            windows::Win32::Foundation::WPARAM(0),
                            windows::Win32::Foundation::LPARAM(0),
                        );
                    },
                    Err(mpsc::TrySendError::Full(_)) => {}
                }
            }
        });
    }
    Ok(rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_only() {
        let input=br#"{"hook_event_name":"PreToolUse","session_id":"abc","tool_name":"exec_command","tool_input":{"cmd":"cargo test --private"},"prompt":"secret","cwd":"C:\\private\\example#1"}"#;
        let event = normalize("Codex", input, 1).unwrap();
        assert_eq!(event.session, "BA7816BF8F01CFEA");
        assert_eq!(event.activity, "Testing");
        assert_eq!(event.project, "example_1");
        let data = serde_json::to_string(&event).unwrap();
        assert!(!data.contains("private") && !data.contains("secret") && !data.contains("cargo"));
        assert!(normalize("Other", input, 1).is_none());
    }
    #[test]
    fn claude_limits_and_test_results() {
        let v = serde_json::json!({"rate_limits":{"five_hour":{"used_percentage":42.5,"resets_at":100}}});
        assert_eq!(limits(&v), Some([(42.5, 100), (0., 0)]));
        assert_eq!(limits(&serde_json::json!({})), None);
        let activity = |source: &str, response: &str| {
            let input = format!(
                r#"{{"hook_event_name":"PostToolUse","session_id":"a","cwd":"C:\\a","tool_response":{response}}}"#
            );
            normalize(source, input.as_bytes(), 1).unwrap().activity
        };
        assert_eq!(activity("Claude", r#"{"interrupted":false}"#), "Passed");
        assert_eq!(activity("Claude", r#"{"interrupted":true}"#), "");
        assert_eq!(activity("Claude", r#"{"filePath":"a"}"#), "");
        assert_eq!(activity("Codex", r#"{"interrupted":false}"#), "");
    }
    #[test]
    fn round_trip() {
        let (name, sid) = identity(true).unwrap();
        let name = format!("{name}.{}", std::process::id());
        let p = pipe(&name, &sid, true).unwrap();
        let taken = || pipe(&name, &sid, true).unwrap_err().kind();
        assert_eq!(taken(), io::ErrorKind::PermissionDenied);
        let rest: Vec<_> = (0..3).map(|_| pipe(&name, &sid, false).unwrap()).collect();
        assert_eq!(taken(), io::ErrorKind::PermissionDenied);
        drop(rest);
        let (tx, rx) = mpsc::channel();
        let payload = serde_json::to_vec(&Event {
            session: "ok".into(),
            ..Default::default()
        })
        .unwrap();
        send(&name, &payload).unwrap();
        // A short-lived client may already have exited before the listener runs.
        std::thread::spawn(move || tx.send(receive(&p)).unwrap());
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(3))
                .unwrap()
                .unwrap()
                .session,
            "ok"
        )
    }
}

#[cfg(test)]
#[test]
#[ignore = "Requires AWESOMO_NATIVE and exclusive access to the test pipe"]
fn standalone_commands() {
    use std::process::{Command, Stdio};
    let rx = listen(true).unwrap();
    assert!(listen(true).is_err());

    let rust = std::env::var("AWESOMO_NATIVE").unwrap();
    {
        let exe = &rust;
        assert!(Command::new(exe)
            .args(["mail", "--test"])
            .status()
            .unwrap()
            .success());
        let e = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(
            (e.source.as_str(), e.kind.as_str(), e.activity.as_str()),
            ("Mail", "Signal", "Mail")
        );
    }
    for args in [
        ["emit", "Git", "Commit"],
        ["calendar", "Teams", "639010000000000000,639010000000000000"],
    ] {
        assert!(Command::new(&rust)
            .args(args)
            .arg("--test")
            .status()
            .unwrap()
            .success());
        let e = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(e.source, args[1]);
        if args[0] == "calendar" {
            assert_eq!(e.starts, Some(vec![639010000000000000]))
        } else {
            assert_eq!(e.activity, "Commit")
        }
    }
    {
        let mut line = Command::new(&rust)
            .args(["--statusline", "--test"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = br#"{"rate_limits":{"five_hour":{"used_percentage":42.4,"resets_at":100},"seven_day":{"used_percentage":18,"resets_at":200}}}"#;
        line.stdin.take().unwrap().write_all(input).unwrap();
        let out = line.wait_with_output().unwrap();
        assert_eq!(
            String::from_utf8(out.stdout).unwrap().trim(),
            "5h 42% · week 18%"
        );
        let e = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(e.limits, Some([(42.4, 100), (18., 200)]));
    }
    for source in ["Codex", "Claude"] {
        for (kind, tool, cmd) in [
            ("PreToolUse", "exec_command", "cargo test"),
            ("PreToolUse", "apply_patch", ""),
            ("PostToolUse", "", ""),
            ("PermissionRequest", "", ""),
            ("Stop", "", ""),
        ] {
            let input = serde_json::json!({"hook_event_name":kind,"tool_name":tool,"tool_input":{"cmd":cmd},"tool_response":{"exit_code":1},"cwd":"C:\\Private\\sample","tool_use_id":"tool1","turn_id":"turn1","session_id":"example","agent_id":"child1","prompt":"should be omitted"});
            {
                let mut c = Command::new(&rust);
                c.arg("--hook");
                let mut child = c
                    .args([source, "--test"])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                child
                    .stdin
                    .take()
                    .unwrap()
                    .write_all(input.to_string().as_bytes())
                    .unwrap();
                let out = child.wait_with_output().unwrap();
                assert!(out.status.success());
                assert_eq!(
                    String::from_utf8(out.stdout).unwrap().trim(),
                    if source == "Codex" { "{}" } else { "" }
                );
                let event = rx.recv_timeout(Duration::from_secs(3)).unwrap();
                assert!(event.stamp > 0);
                assert_eq!(
                    event.pids.contains(&std::process::id()),
                    matches!(kind, "PermissionRequest" | "Stop"),
                    "{kind} {:?}",
                    event.pids
                );
                assert_eq!(event.source, source);
                assert_eq!(
                    event.kind,
                    if kind == "PostToolUse" {
                        "PostToolUseFailure"
                    } else {
                        kind
                    }
                );
                assert!(!serde_json::to_string(&event)
                    .unwrap()
                    .contains("should be omitted"));
            }
        }
    }
}
