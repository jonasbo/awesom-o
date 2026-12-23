//! What happened today, for the daily report. It holds counts and no names.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub date: String,
    pub turns: u32,
    pub passed: u32,
    pub failed: u32,
    pub waits: u32,
    pub waited_seconds: u64,
    pub focus_minutes: u32,
    pub reported: bool,
}
fn count(n: u32, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
impl Day {
    pub fn empty(&self) -> bool {
        self.turns + self.passed + self.failed + self.waits + self.focus_minutes == 0
    }
    /// Starts over when the date changed.
    pub fn roll(&mut self, date: &str) -> bool {
        let new = self.date != date;
        if new {
            *self = Self {
                date: date.into(),
                ..Self::default()
            }
        }
        new
    }
    pub fn report(&self, robot: bool) -> String {
        if self.empty() {
            return if robot {
                "Today: nothing. It was my best work.".into()
            } else {
                "Nothing recorded today.".into()
            };
        }
        let mut lines = vec![if robot {
            "Today, by me and some others:".to_string()
        } else {
            "Today:".to_string()
        }];
        if self.turns > 0 {
            lines.push(count(
                self.turns,
                "agent turn finished",
                "agent turns finished",
            ));
        }
        if self.passed + self.failed > 0 {
            lines.push(format!(
                "{} passed, {} failed",
                count(self.passed, "test run", "test runs"),
                self.failed
            ));
        }
        if self.waits > 0 {
            let time = match self.waited_seconds {
                s if s < 60 => format!("{s} seconds"),
                s => count((s / 60) as u32, "minute", "minutes"),
            };
            lines.push(format!(
                "{} for you, {time} in total",
                count(self.waits, "wait", "waits")
            ));
        }
        if self.focus_minutes > 0 {
            lines.push(format!(
                "{} of focus",
                count(self.focus_minutes, "minute", "minutes")
            ));
        }
        if robot {
            lines.push("You may go home now.".into());
        }
        lines.join("\n")
    }
}
#[test]
fn reports() {
    let mut day = Day::default();
    assert!(day.roll("2026-12-23") && !day.roll("2026-12-23"));
    assert_eq!(day.report(false), "Nothing recorded today.");
    day.turns = 1;
    day.passed = 8;
    day.failed = 3;
    day.waits = 2;
    day.waited_seconds = 840;
    day.focus_minutes = 50;
    assert_eq!(
        day.report(false),
        "Today:\n1 agent turn finished\n8 test runs passed, 3 failed\n2 waits for you, 14 minutes in total\n50 minutes of focus"
    );
    assert!(day.report(true).contains("8 test runs passed, 3 failed"));
    assert!(day.roll("2026-12-24") && day.empty());
}
