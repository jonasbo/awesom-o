use serde_json::Value;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

static UNTIL: AtomicU64 = AtomicU64::new(0);
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn exhausted_until(limits: &Value) -> u64 {
    ["primary", "secondary"]
        .iter()
        .filter_map(|&key| {
            let w = &limits[key];
            if matches!(w["window_minutes"].as_u64(), Some(300 | 10080))
                && w["used_percent"].as_f64()? >= 95.
            {
                w["resets_at"].as_u64()
            } else {
                None
            }
        })
        .max()
        .unwrap_or(0)
}
fn snapshot(bytes: &[u8]) -> Option<u64> {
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
            return Some(exhausted_until(limits));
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
                        if let Some(end) = snapshot(&buf) {
                            UNTIL.store(end, Ordering::Relaxed);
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
    UNTIL.load(Ordering::Relaxed) > now()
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
fn either_limit_triggers_and_recovers() {
    for (a, b, end) in [
        (94., 94., 0),
        (95., 70., 100),
        (2., 99., 200),
        (100., 100., 200),
    ] {
        let row = serde_json::json!({"payload":{"type":"token_count","rate_limits":{"limit_id":"codex","primary":{"window_minutes":300,"used_percent":a,"resets_at":100},"secondary":{"window_minutes":10080,"used_percent":b,"resets_at":200}}}});
        assert_eq!(snapshot(row.to_string().as_bytes()), Some(end));
    }
}
