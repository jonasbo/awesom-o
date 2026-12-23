use crate::{
    hooks::{self, Event},
    Fallible,
};
use std::collections::{BTreeSet, VecDeque};
pub const SOURCES: [&str; 10] = [
    "Outlook",
    "Teams",
    "VisualStudio",
    "VSCode",
    "Git",
    "Windows",
    "Browser",
    "PowerShell",
    "Docker",
    "Excel",
];
const LIMIT: i64 = 3155378975999999999;
const MINUTE: i64 = 600_000_000;
pub fn source(s: &str) -> Option<&'static str> {
    SOURCES
        .into_iter()
        .chain(["Mail", "Health"])
        .find(|n| *n == s)
}
fn pose(activity: &str) -> Option<&'static str> {
    Some(match activity {
        "Mail" => "Mail",
        "Meeting" => "Meeting",
        "InMeeting" => "Salute",
        "Call" | "Mention" => "Attention",
        "Build" => "Building",
        "Debug" => "Debugging",
        "Test" => "Testing",
        "Passed" => "Passed",
        "Failed" => "Failed",
        "Download" => "Package",
        "Command" => "Terminal",
        "Conflict" | "Error" => "Error",
        "Commit" | "Complete" => "Success",
        "Merge" => "Coding",
        "LowBattery" => "Warning",
        "Calculate" => "Calculating",
        "Idle" => "Idle",
        _ => return None,
    })
}
fn valid(s: &str, a: &str) -> bool {
    (s == "Mail" && a == "Mail") || (SOURCES.contains(&s) && pose(a).is_some())
}
fn parse(args: &[&str]) -> Fallible<Event> {
    let mut e = Event {
        stamp: hooks::utc(),
        ..Default::default()
    };
    match args {
        ["mail"] => return parse(&["emit", "Mail", "Mail"]),
        ["emit", s, a] if valid(s, a) => {
            e.source = s.to_string();
            e.kind = "Signal".into();
            e.activity = a.to_string();
        }
        ["calendar", s, t] if matches!(*s, "Outlook" | "Teams") => {
            e.source = s.to_string();
            e.kind = "Calendar".into();
            e.activity = "Meeting".into();
            let mut starts = BTreeSet::new();
            if *t != "none" {
                for item in t.split(',') {
                    let n = item.trim().parse::<i64>()?;
                    if !(0..=LIMIT).contains(&n) {
                        return Err("Invalid UTC ticks".into());
                    }
                    starts.insert(n);
                }
            }
            e.starts = Some(starts.into_iter().take(100).collect())
        }
        _ => {
            return Err(
                "Expected mail, emit SOURCE EVENT or calendar Teams|Outlook TICKS|none".into(),
            )
        }
    }
    Ok(e)
}
pub fn cli(args: &[String]) -> Fallible<()> {
    let mut params: Vec<_> = args.iter().map(String::as_str).collect();
    let test = params.last() == Some(&"--test");
    if test {
        params.pop();
    }
    hooks::signal(parse(&params)?, test)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Notice {
    pub action: &'static str,
    pub source: &'static str,
    until: u64,
}
#[derive(Default)]
pub struct Queue {
    snapshots: [Vec<i64>; 2],
    announced: BTreeSet<i64>,
    pending: VecDeque<Notice>,
    current: Option<Notice>,
    signal: Option<Notice>,
}
impl Queue {
    /// The known meetings, in UTC ticks.
    pub fn starts(&self, enabled: impl Fn(&str) -> bool) -> Vec<i64> {
        let mut all: Vec<_> = SOURCES[..2]
            .iter()
            .zip(&self.snapshots)
            .filter(|(source, _)| enabled(source))
            .flat_map(|(_, starts)| starts.iter().copied())
            .collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    pub fn excel(&mut self, action: &'static str, now: u64, busy: bool) {
        if busy || self.current.is_some() || !self.pending.is_empty() {
            return;
        }
        if action == "Calculating" && self.signal.is_some_and(|s| s.until > now) {
            return;
        }
        self.signal = Some(Notice {
            source: "Excel",
            action,
            until: now + 3000,
        });
    }
    pub fn receive(
        &mut self,
        e: Event,
        now: u64,
        paused: bool,
        busy: bool,
        enabled: impl Fn(&str) -> bool,
    ) {
        if e.kind == "Calendar" {
            if let Some(i) = SOURCES[..2].iter().position(|s| *s == e.source) {
                if let Some(times) = e.starts {
                    self.snapshots[i] = times
                        .into_iter()
                        .filter(|n| (1..=LIMIT).contains(n))
                        .take(100)
                        .collect()
                }
            }
            return;
        }
        if paused || e.kind != "Signal" || !valid(&e.source, &e.activity) || !enabled(&e.source) {
            return;
        }
        let source = source(&e.source).unwrap();
        let action = pose(&e.activity).unwrap();
        if matches!(action, "Meeting" | "Mail") {
            self.enqueue(action, source, now)
        } else if !busy && self.current.is_none() {
            self.signal = Some(Notice {
                action,
                source,
                until: now + 5000,
            })
        }
    }
    pub fn enqueue(&mut self, action: &'static str, source: &'static str, now: u64) {
        if self
            .current
            .is_some_and(|n| n.action == action && n.until > now)
            || self
                .pending
                .iter()
                .any(|n| n.action == action && n.until > now)
        {
            return;
        }
        let n = Notice {
            action,
            source,
            until: now + 90000,
        };
        if action == "Alarm" {
            self.pending.push_front(n)
        } else {
            self.pending.push_back(n)
        }
    }
    pub fn schedule(
        &mut self,
        now: u64,
        utc: i64,
        minutes: u32,
        enabled: impl Fn(&str) -> bool,
    ) -> u32 {
        self.announced.retain(|t| *t > utc);
        let mut wait = u32::MAX;
        if minutes == 0 {
            return wait;
        }
        for (i, &source) in SOURCES[..2].iter().enumerate() {
            if !enabled(source) {
                continue;
            }
            let mut due = false;
            for &start in &self.snapshots[i] {
                if start <= utc || self.announced.contains(&start) {
                    continue;
                }
                let remaining = start - utc - i64::from(minutes) * MINUTE;
                if remaining <= 0 {
                    self.announced.insert(start);
                    due = true
                } else {
                    wait = wait.min((remaining / 10000 + 1).clamp(20, 3600000) as u32)
                }
            }
            if due {
                self.enqueue("Meeting", source, now)
            }
        }
        wait
    }
    pub fn tick(
        &mut self,
        now: u64,
        paused: bool,
        held: bool,
        priority: Option<u8>,
    ) -> Option<Notice> {
        self.pending
            .retain(|n| n.until > now && (!paused || n.action == "Alarm"));
        if self.signal.is_some_and(|n| {
            n.until <= now
                || if paused {
                    n.source != "Excel"
                } else {
                    priority.is_some()
                }
        }) {
            self.signal = None
        }
        if paused && self.current.is_some_and(|n| n.action != "Alarm") {
            self.current = None
        }
        if held {
            return self.current;
        }
        let urgent = !paused && priority.is_some_and(|p| p >= 80);
        if urgent
            || self.current.is_some_and(|n| n.until <= now)
            || self.pending.front().is_some_and(|n| n.action == "Alarm")
        {
            self.current = None
        }
        if urgent {
            return None;
        }
        if self.current.is_none() {
            if let Some(n) = self.pending.pop_front() {
                self.current = Some(Notice {
                    until: now + 6000,
                    ..n
                });
                self.signal = None
            }
        }
        self.current.or(self.signal)
    }
}

use std::cell::Cell;
thread_local! {
 static LOW:Cell<bool>=const{Cell::new(false)};
 static PENDING:Cell<bool>=const{Cell::new(false)};
}
pub fn power_change() {
    use windows_sys::Win32::System::Power::*;
    if !crate::desktop::accepts("Windows") {
        return;
    }
    let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut status) } != 0 {
        let low = status.ACLineStatus == 0 && status.BatteryLifePercent <= 15;
        if !LOW.replace(low) && low {
            PENDING.set(true)
        }
    }
}
pub fn battery() -> bool {
    PENDING.replace(false)
}
pub fn battery_event() -> Event {
    parse(&["emit", "Windows", "LowBattery"]).unwrap()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meeting_snapshot() {
        let mut q = Queue::default();
        let utc = hooks::utc();
        let start = utc + 4 * MINUTE;
        for s in ["Teams", "Outlook"] {
            let e = parse(&["calendar", s, &format!("{start},{start},1")]).unwrap();
            assert_eq!(e.starts.as_deref(), Some([1, start].as_slice()));
            q.receive(e, 0, false, false, |_| true);
        }
        assert_eq!(q.starts(|_| true), [1, start]);
        assert!(q.starts(|_| false).is_empty());
        assert_eq!(q.schedule(0, utc, 0, |_| true), u32::MAX);
        assert_eq!(q.schedule(0, utc, 3, |_| true), 60001);
        q.schedule(0, utc, 5, |_| false);
        assert!(q.pending.is_empty());
        q.schedule(0, utc, 5, |_| true);
        assert_eq!(q.pending.len(), 1);
        assert_eq!(q.tick(2, false, false, None).unwrap().action, "Meeting");
        q.schedule(6100, utc, 5, |_| true);
        assert!(q.tick(6100, false, false, None).is_none());
        q.receive(
            parse(&["calendar", "Teams", "none"]).unwrap(),
            6200,
            false,
            false,
            |_| true,
        );
        assert!(q.snapshots[1].is_empty());
        assert!(parse(&["calendar", "Git", "none"]).is_err());
        assert!(parse(&["calendar", "Teams", "-1"]).is_err());
    }
    #[test]
    fn notices_and_priorities() {
        let mut q = Queue::default();
        let mail = || parse(&["mail"]).unwrap();
        q.receive(mail(), 0, false, false, |_| false);
        q.receive(mail(), 0, true, false, |_| true);
        assert!(q.pending.is_empty());
        for _ in 0..2 {
            q.receive(mail(), 1, false, true, |_| true);
        }
        assert_eq!(q.pending.len(), 1);
        assert!(q.tick(10, false, false, Some(85)).is_none());
        assert!(q.tick(12, false, true, None).is_none());
        assert_eq!(q.tick(20, false, false, Some(45)).unwrap().action, "Mail");
        q.receive(mail(), 25, false, false, |_| true);
        assert!(q.tick(6020, false, false, None).is_none());
        q.receive(mail(), 6100, false, true, |_| true);
        assert!(q.tick(96100, false, false, None).is_none());
        q.enqueue("Alarm", "Health", 96101);
        assert_eq!(q.tick(96101, true, false, None).unwrap().action, "Alarm");
    }
    #[test]
    fn application_signals() {
        let mut q = Queue::default();
        assert!(parse(&["emit", "Mail", "Failed"]).is_err());
        assert!(parse(&["emit", "Git", "Unknown"]).is_err());
        let build = || parse(&["emit", "Docker", "Build"]).unwrap();
        q.receive(build(), 0, false, true, |_| true);
        assert_eq!(q.tick(0, false, false, None), None);
        q.receive(build(), 1, false, false, |_| true);
        assert_eq!(q.tick(1, false, false, None).unwrap().action, "Building");
        assert_eq!(q.tick(5001, false, false, None), None);
        for key in "Mail Meeting InMeeting Call Mention Build Debug Test Passed Failed Download Command Conflict Commit Merge LowBattery Complete Error Calculate Idle".split_whitespace(){
 assert!(crate::reactions::index(pose(key).unwrap()).is_some())
 }
    }
}
