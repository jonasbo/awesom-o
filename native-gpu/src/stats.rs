//! What happened today, for the daily report, and the work that agents left unfinished.
use crate::board::{Item, News};
use serde::{Deserialize, Serialize};
/// How an agent left its work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum State {
    #[default]
    Working,
    Asked,
    Failed,
    Tests,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Left {
    pub source: String,
    pub session: String,
    pub project: String,
    pub state: State,
    /// Its last test run failed.
    pub failing: bool,
    pub date: String,
    /// The date of the briefing that told about it.
    pub told: String,
}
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
    pub briefed: bool,
    pub left: Vec<Left>,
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
                // Unfinished work outlives the day.
                left: std::mem::take(&mut self.left),
                ..Self::default()
            }
        }
        new
    }
    /// Keeps track of the work of one session.
    pub fn follow(&mut self, item: &Item) {
        let found = self
            .left
            .iter()
            .position(|l| l.source == item.source && l.session == item.session);
        if item.news == News::Closed {
            if let Some(i) = found {
                self.left.remove(i);
            }
            return;
        }
        let mut l = found.map(|i| self.left.remove(i)).unwrap_or_else(|| Left {
            source: item.source.clone(),
            session: item.session.clone(),
            project: item.project.clone(),
            ..Default::default()
        });
        match item.news {
            News::Started | News::Answered(_) => l.state = State::Working,
            News::Asked => l.state = State::Asked,
            News::TurnFailed => l.state = State::Failed,
            News::Passed => l.failing = false,
            News::Failed => l.failing = true,
            News::Done(_) if l.failing => l.state = State::Tests,
            News::Done(_) | News::Closed => return,
        }
        l.date = self.date.clone();
        l.told.clear();
        self.left.push(l);
        // The newest are last.
        if self.left.len() > 32 {
            self.left.remove(0);
        }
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
                "{} for you, {time}",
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
        "Today:\n1 agent turn finished\n8 test runs passed, 3 failed\n2 waits for you, 14 minutes\n50 minutes of focus"
    );
    assert!(day.report(true).contains("8 test runs passed, 3 failed"));
    assert!(day.roll("2026-12-24") && day.empty());
}
#[test]
fn follows_unfinished_work() {
    let mut day = Day::default();
    day.roll("2026-12-22");
    let mut hear = |session: &str, news| {
        day.follow(&Item {
            news,
            source: "Claude".into(),
            session: session.into(),
            project: session.into(),
        })
    };
    for name in ["done", "asked", "answered", "tests", "fixed", "closed"] {
        hear(name, News::Started)
    }
    hear("done", News::Done(1));
    hear("asked", News::Asked);
    hear("answered", News::Asked);
    hear("answered", News::Answered(1));
    hear("tests", News::Failed);
    hear("tests", News::Done(1));
    hear("fixed", News::Failed);
    hear("fixed", News::Passed);
    hear("fixed", News::Done(1));
    hear("closed", News::Asked);
    hear("closed", News::Closed);
    hear("error", News::TurnFailed);
    day.roll("2026-12-23");
    let left: Vec<_> = day
        .left
        .iter()
        .map(|l| (l.project.as_str(), l.state))
        .collect();
    assert_eq!(
        left,
        [
            ("asked", State::Asked),
            ("answered", State::Working),
            ("tests", State::Tests),
            ("error", State::Failed)
        ]
    );
}
