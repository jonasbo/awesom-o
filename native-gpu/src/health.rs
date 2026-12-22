use std::{
    cell::RefCell,
    collections::HashSet,
    ffi::c_void,
    ptr::{null, null_mut},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;

struct Target {
    host: String,
    path: String,
    port: u16,
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn target(url: &str) -> Option<Target> {
    if url.len() > 8192
        || url.contains(['#', '\\'])
        || url.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['?', '/']).next()?;
    if !scheme.eq_ignore_ascii_case("https")
        || authority.is_empty()
        || authority.contains('@')
        || authority.ends_with(':')
    {
        return None;
    }
    let input = wide(url);
    unsafe {
        let mut c: URL_COMPONENTS = std::mem::zeroed();
        c.dwStructSize = std::mem::size_of_val(&c) as _;
        c.dwHostNameLength = u32::MAX;
        c.dwUserNameLength = u32::MAX;
        c.dwPasswordLength = u32::MAX;
        if WinHttpCrackUrl(input.as_ptr(), 0, 0, &mut c) == 0
            || c.nScheme != WINHTTP_INTERNET_SCHEME_HTTPS
            || c.dwHostNameLength == 0
            || c.dwUserNameLength != 0
            || c.dwPasswordLength != 0
            || c.nPort == 0
        {
            return None;
        }
        let host = String::from_utf16(std::slice::from_raw_parts(
            c.lpszHostName,
            c.dwHostNameLength as usize,
        ))
        .ok()?;
        let suffix = &rest[authority.len()..];
        let path = if suffix.starts_with('/') {
            suffix.to_owned()
        } else {
            format!("/{suffix}")
        };
        Some(Target {
            host,
            path,
            port: c.nPort,
        })
    }
}
pub fn validate(urls: &[String], enabled: bool) -> bool {
    urls.len() <= 32 && (!enabled || !urls.is_empty()) && urls.iter().all(|u| target(u).is_some())
}
fn classify(status: u32, body: &str) -> String {
    if !(200..300).contains(&status) {
        return format!("HTTP {status}");
    }
    let s = body.trim().trim_start_matches('\u{feff}').trim();
    let text = if s.starts_with('{') {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(s) else {
            return "Invalid response".into();
        };
        let Some(field) = ["status", "Status", "healthy"]
            .iter()
            .find_map(|k| v.get(*k))
        else {
            return "Missing status".into();
        };
        field
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| field.to_string())
    } else {
        s.to_string()
    };
    match text.trim_matches('"').to_ascii_lowercase().as_str() {
        "healthy" | "ok" | "up" | "true" | "pass" => "Healthy",
        "degraded" => "Degraded",
        "unhealthy" | "down" | "false" | "fail" => "Unhealthy",
        _ => "Unexpected response",
    }
    .into()
}
struct Handle(*mut c_void);
impl Handle {
    fn new(h: *mut c_void) -> Option<Self> {
        if h.is_null() {
            None
        } else {
            Some(Self(h))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn request(t: &Target, deadline: Instant) -> Option<String> {
    unsafe {
        let (proxy, security) = (WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE);
        #[cfg(test)]
        let (proxy, security) = if t.host == "127.0.0.1" {
            (WINHTTP_ACCESS_TYPE_NO_PROXY, 0)
        } else {
            (proxy, security)
        };
        let session = Handle::new(WinHttpOpen(
            wide("AWESOM-O 3000").as_ptr(),
            proxy,
            null(),
            null(),
            0,
        ))?;
        if WinHttpSetTimeouts(session.0, 8000, 8000, 8000, 8000) == 0 {
            return None;
        }
        let conn = Handle::new(WinHttpConnect(session.0, wide(&t.host).as_ptr(), t.port, 0))?;
        let req = Handle::new(WinHttpOpenRequest(
            conn.0,
            null(),
            wide(&t.path).as_ptr(),
            null(),
            null(),
            null(),
            security,
        ))?;
        let flags =
            WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_AUTHENTICATION;
        if WinHttpSetOption(
            req.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&flags as *const u32).cast(),
            4,
        ) == 0
            || WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, null_mut()) == 0
        {
            return None;
        }
        let mut status = 0u32;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut 4,
            null_mut(),
        ) == 0
        {
            return None;
        }
        if !(200..300).contains(&status) {
            return Some(classify(status, ""));
        }
        let mut body = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let mut n = 0;
            if Instant::now() >= deadline
                || WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) == 0
            {
                return None;
            }
            if n == 0 {
                break;
            }
            if body.len() + n as usize > 65536 {
                return None;
            }
            body.extend_from_slice(&buf[..n as usize]);
        }
        Some(classify(status, &String::from_utf8_lossy(&body)))
    }
}

struct Batch {
    rx: Receiver<(usize, String)>,
    end: u64,
    results: Vec<Option<String>>,
}
#[derive(Default)]
struct Monitor {
    urls: Vec<String>,
    interval: u64,
    next: u64,
    batch: Option<Batch>,
    failed: HashSet<String>,
    report: String,
}
impl Monitor {
    fn configure(&mut self, urls: &[String], seconds: u32) {
        self.next = 0;
        self.batch = None;
        self.urls = urls.to_vec();
        self.interval = seconds.clamp(15, 3600) as u64 * 1000;
        self.failed.retain(|url| self.urls.contains(url));
        self.report = if urls.is_empty() {
            "Monitoring off"
        } else {
            "Checking…"
        }
        .into();
    }
    fn begin(&mut self, now: u64) {
        let (tx, rx) = mpsc::channel();
        let deadline = Instant::now() + Duration::from_secs(8);
        for (i, url) in self.urls.iter().enumerate() {
            let Some(t) = target(url) else { continue };
            let sender = tx.clone();
            let _ = std::thread::Builder::new().spawn(move || {
                let result = request(&t, deadline);
                let status = if Instant::now() >= deadline {
                    "Timed out".into()
                } else {
                    result.unwrap_or_else(|| "Unreachable".into())
                };
                let _ = sender.send((i, status));
            });
        }
        self.batch = Some(Batch {
            rx,
            end: now + 8000,
            results: vec![None; self.urls.len()],
        });
        self.next = now + self.interval;
    }
    fn poll(&mut self, now: u64) -> (u32, Option<Vec<String>>) {
        if self.urls.is_empty() {
            return (u32::MAX, None);
        }
        if self.batch.is_none() && now >= self.next {
            self.begin(now)
        }
        let wait = self.next.saturating_sub(now) as u32;
        let Some(batch) = &mut self.batch else {
            return (wait, None);
        };
        for (i, v) in batch.rx.try_iter() {
            batch.results[i] = Some(v)
        }
        if now < batch.end && batch.results.iter().any(Option::is_none) {
            return (125, None);
        }
        let batch = self.batch.take().unwrap();
        let mut alerts = vec![];
        let mut local = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut local) };
        self.report = format!(
            "Last check at {:02}:{:02}:{:02}",
            local.wHour, local.wMinute, local.wSecond
        );
        for (url, v) in self.urls.iter().zip(batch.results) {
            let status = v.as_deref().unwrap_or("Timed out");
            self.report.push_str(&format!("\r\n{status}    {url}"));
            if status == "Healthy" {
                self.failed.remove(url);
            } else if self.failed.insert(url.clone()) {
                if let Some(t) = target(url) {
                    alerts.push(format!("{} ({status})", t.host))
                }
            }
        }
        (wait, Some(alerts))
    }
}
thread_local! {static MONITOR:RefCell<Monitor>=RefCell::new(Monitor::default());}
pub fn configure(urls: &[String], seconds: u32) {
    MONITOR
        .with_borrow_mut(|m| m.configure(if validate(urls, false) { urls } else { &[] }, seconds));
}
// Supply a completed batch to the offscreen smoke test. Never schedule a request.
pub fn simulate_failure() {
    MONITOR.with_borrow_mut(|m| {
        let (_, rx) = mpsc::channel();
        m.configure(&["https://example.test/health".into()], 60);
        m.next = u64::MAX;
        m.batch = Some(Batch {
            rx,
            end: 0,
            results: vec![Some(classify(503, ""))],
        });
    });
}
pub fn label() -> String {
    MONITOR.with_borrow(|m| {
        if m.urls.is_empty() {
            "Settings and health checks…".into()
        } else if m.failed.is_empty() {
            if m.report.starts_with("Last") {
                "Settings · all healthy…".into()
            } else {
                "Settings · checking…".into()
            }
        } else {
            format!("Settings · {} failing…", m.failed.len())
        }
    })
}
pub fn report() -> String {
    MONITOR.with_borrow(|m| m.report.clone())
}
pub fn poll(now: u64) -> (u32, Option<Vec<String>>) {
    MONITOR.with_borrow_mut(|m| m.poll(now))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn input_and_results() {
        let t = target("https://service.example:4443/check?x=3").unwrap();
        assert_eq!(t.host, "service.example");
        assert_eq!(t.path, "/check?x=3");
        assert_eq!(t.port, 4443);
        for v in [
            "http://localhost",
            "https://user:pass@host/",
            "https://a/b#fragment",
            "https:///bad",
            "https://domain\\@evil",
            "file:///local",
            "https://host:99999",
            "https://s/ bad",
        ] {
            assert!(target(v).is_none(), "{v}")
        }
        assert!(!validate(&[], true));
        assert!(!validate(&vec!["https://host".into(); 33], true));
        for (body, result) in [
            (r#"{"healthy":true}"#, "Healthy"),
            (r#"{"Status":"Degraded"}"#, "Degraded"),
            (" \u{feff} OK  ", "Healthy"),
            ("fail", "Unhealthy"),
            (r#"{"status":"Unhealthy","healthy":true}"#, "Unhealthy"),
            ("{}", "Missing status"),
            ("{", "Invalid response"),
            ("online", "Unexpected response"),
        ] {
            assert_eq!(classify(200, body), result);
        }
        assert_eq!(classify(503, "ok"), "HTTP 503");
    }
    #[test]
    fn recovery_timeout_and_reconfigure() {
        let mut m = Monitor::default();
        let urls = ["https://service.example/check?x=abc".to_string()];
        m.configure(&urls, 60);
        m.next = 60000;
        for (result, count) in [
            ("Degraded", 1),
            ("HTTP 500", 0),
            ("Healthy", 0),
            ("Unreachable", 1),
        ] {
            let (tx, rx) = mpsc::channel();
            tx.send((0, result.to_string())).unwrap();
            m.batch = Some(Batch {
                rx,
                end: 8000,
                results: vec![None],
            });
            let messages = m.poll(10).1.unwrap();
            assert_eq!(messages.len(), count);
            if count == 1 {
                assert_eq!(messages[0], format!("service.example ({result})"))
            }
        }
        let (_, rx) = mpsc::channel();
        m.batch = Some(Batch {
            rx,
            end: 8000,
            results: vec![None],
        });
        assert_eq!(m.poll(7999), (125, None));
        assert_eq!(m.poll(8000).1.unwrap().len(), 0);
        assert!(m.report.contains("Timed out"));
        m.configure(&[], 60);
        assert!(m.failed.is_empty());
        assert_eq!(m.poll(9000), (u32::MAX, None));
    }
    #[test]
    #[ignore = "Uses a local test socket only"]
    fn winhttp_loopback() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        for (status, body, expected) in [
            (200, "{\"healthy\":true}".to_string(), Some("Healthy")),
            (302, String::new(), Some("HTTP 302")),
            (200, "x".repeat(65537), None),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let server = std::thread::spawn(move || {
                let (mut client, _) = listener.accept().unwrap();
                client
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut buf = [0; 4096];
                let n = client.read(&mut buf).unwrap();
                assert!(buf[..n].starts_with(b"GET /check?x=3 HTTP/"));
                let _=write!(client,"HTTP/1.1 {status} Test\r\nLocation: /other\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
            });
            let endpoint = Target {
                host: "127.0.0.1".into(),
                path: "/check?x=3".into(),
                port,
            };
            let result = request(&endpoint, Instant::now() + Duration::from_secs(8));
            assert_eq!(result.as_deref(), expected);
            server.join().unwrap();
        }
    }
}
