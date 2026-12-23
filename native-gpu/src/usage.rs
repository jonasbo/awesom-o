use serde_json::Value;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Percent used and the reset in Unix seconds, for the 5-hour and the weekly limit.
pub type Limits = [(f64, u64); 2];
pub const AGENTS: [&str; 2] = ["Codex", "Claude"];
static LIMITS: Mutex<[Limits; 2]> = Mutex::new([[(0., 0); 2]; 2]);
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn windows(limits: &Value) -> Limits {
    let mut found = Limits::default();
    for key in ["primary", "secondary"] {
        let w = &limits[key];
        let slot = match w["window_minutes"].as_u64() {
            Some(300) => 0,
            Some(10080) => 1,
            _ => continue,
        };
        if let Some(limit) = w["used_percent"].as_f64().zip(w["resets_at"].as_u64()) {
            found[slot] = limit
        }
    }
    found
}
pub fn set(agent: &str, limits: Limits) {
    if let Some(i) = AGENTS.iter().position(|a| *a == agent) {
        LIMITS.lock().unwrap()[i] = limits
    }
}
/// The fullest limit that has not been reset yet: the agent, percent used and the reset.
fn fullest(all: &[Limits; 2], now: u64) -> Option<(&'static str, f64, u64)> {
    AGENTS
        .iter()
        .zip(all)
        .flat_map(|(agent, limits)| limits.iter().map(|l| (*agent, l.0, l.1)))
        .filter(|l| l.2 > now)
        .max_by(|a, b| a.1.total_cmp(&b.1))
}
pub fn top() -> Option<(&'static str, f64, u64)> {
    fullest(&LIMITS.lock().unwrap(), now())
}
fn snapshot(bytes: &[u8]) -> Option<Limits> {
    for line in bytes.rsplit(|&b| b == b'\n') {
        if !line.windows(13).any(|s| s == b"\"rate_limits\"") {
            continue;
        }
        if !line.windows(13).any(|s| s == b"\"token_count\"") {
            continue;
        }
        let Ok(record) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        let p = &record["payload"];
        let limits = &p["rate_limits"];
        if p["type"] == "token_count"
            && limits["limit_id"] == "codex"
            && (limits["primary"].is_object() || limits["secondary"].is_object())
        {
            return Some(windows(limits));
        }
    }
    None
}
// Inspect only bounded tails of recent local Codex sessions, off the UI thread.
pub fn start() {
    let Some(root) = std::env::var_os("CODEX_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|p| std::path::PathBuf::from(p).join(".codex"))
        })
    else {
        return;
    };
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            let mut folders = vec![root.join("sessions")];
            for _ in 0..3 {
                folders = folders
                    .iter()
                    .flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten())
                    .filter(|e| {
                        e.file_type().is_ok_and(|f| f.is_dir())
                            && e.file_name().to_string_lossy().parse::<u32>().is_ok()
                    })
                    .map(|e| e.path())
                    .collect();
                folders.sort();
                folders.reverse();
                folders.truncate(2);
            }
            let mut files: Vec<_> = folders
                .iter()
                .flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten())
                .filter(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
                .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
                .collect();
            files.sort_by(|a, b| b.0.cmp(&a.0));
            if files.first() != last.as_ref() {
                last = files.first().cloned();
                for (_, path) in files.iter().take(4) {
                    let Ok(mut f) = fs::File::open(path) else {
                        continue;
                    };
                    let Ok(meta) = f.metadata() else { continue };
                    if f.seek(SeekFrom::Start(meta.len().saturating_sub(524288)))
                        .is_err()
                    {
                        continue;
                    }
                    let mut buf = Vec::new();
                    if f.take(524288).read_to_end(&mut buf).is_ok() {
                        if let Some(limits) = snapshot(&buf) {
                            set("Codex", limits);
                            break;
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}
pub fn low() -> bool {
    top().is_some_and(|l| l.1 >= 95.)
}
pub fn fatigue(p: &mut crate::motion::Pose, t: f32, amount: f32) {
    let droop = 0.5 + 0.5 * (t * 2.2).sin();
    p.open *= 1. - amount * (0.44 + 0.29 * droop);
    p.nod += amount * (13. + 11. * droop);
    p.tilt += 0.12 * amount;
    p.eye_y += 12. * amount;
    p.sad = p.sad.max(amount * 0.85);
    p.bob += amount * 5. * droop;
}
#[test]
fn the_fullest_limit_counts_until_its_reset() {
    let row = serde_json::json!({"payload":{"type":"token_count","rate_limits":{"limit_id":"codex","primary":{"window_minutes":300,"used_percent":95.0,"resets_at":100},"secondary":{"window_minutes":10080,"used_percent":70.0,"resets_at":200}}}});
    let codex = snapshot(row.to_string().as_bytes()).unwrap();
    assert_eq!(codex, [(95., 100), (70., 200)]);
    let all = [codex, [(80., 150), (0., 0)]];
    assert_eq!(fullest(&all, 50), Some(("Codex", 95., 100)));
    assert_eq!(fullest(&all, 100), Some(("Claude", 80., 150)));
    assert_eq!(fullest(&all, 150), Some(("Codex", 70., 200)));
    assert_eq!(fullest(&all, 200), None);
}
