use crate::hooks::Event;
use std::collections::{HashMap, HashSet};
/// What an event meant, for his remarks and the daily report. Times are in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum News {
    /// Works again, after a prompt or after he lost track of it.
    Started,
    /// Stopped or closed by the user.
    Closed,
    Asked,
    Answered(u64),
    Done(u64),
    TurnFailed,
    Passed,
    Failed,
}
#[derive(Clone, Copy, Default, PartialEq)]
enum Lamp {
    #[default]
    Off,
    Red,
    Green,
}
#[derive(Default)]
pub struct Board {
    pub rows: HashMap<(String, String), Session>,
    pub news: Vec<Item>,
}
pub struct Item {
    pub news: News,
    pub source: String,
    pub session: String,
    pub project: String,
}
#[derive(Default)]
pub struct Session {
    pub source: String,
    pub project: String,
    pub detail: &'static str,
    pub pose: &'static str,
    pub priority: u8,
    pub updated: u64,
    expires: u64,
    preview: (&'static str, u64),
    turn: String,
    started: i64,
    ended: i64,
    tools: Vec<(String, String)>,
    closed: HashSet<String>,
    children: HashSet<String>,
    waiting: String,
    pub window: i64,
    pub pids: Vec<u32>,
    asked: Option<u64>,
    seen: bool,
    began: u64,
    revision: u32,
    lamp: Lamp,
}
impl Session {
    fn waits(&self) -> bool {
        matches!(self.priority, 85 | 90)
    }
    /// How long he has been waiting for the user, unless the user has already looked.
    pub fn waiting(&self, now: u64) -> Option<u64> {
        self.asked
            .filter(|_| self.waits() && !self.seen)
            .map(|at| now.saturating_sub(at))
    }
    /// A question that the user has seen makes room for other work.
    pub fn rank(&self) -> u8 {
        if self.waits() && self.seen {
            41
        } else {
            self.priority
        }
    }
    pub fn child_count(&self) -> usize {
        self.children.len()
    }
    fn set(&mut self, now: u64, state: (&'static str, &'static str, u8, u64)) {
        let (detail, pose, priority, seconds) = state;
        self.revision = self.revision.wrapping_add(1);
        if !matches!(priority, 85 | 90) {
            self.asked = None;
            self.seen = false
        } else if !self.waits() {
            self.asked = Some(now)
        }
        self.updated = now;
        self.expires = now + seconds * 1000;
        self.detail = detail;
        self.pose = pose;
        self.priority = priority;
        if matches!(priority, 50 | 52) {
            self.preview = (
                pose,
                now + match pose {
                    "Typing" => 2200,
                    "Phone" => 2800,
                    _ => 1800,
                },
            )
        } else if priority != 40 {
            self.preview = ("", 0)
        }
    }
    pub fn wake_after(&self, now: u64) -> u32 {
        let due = if self.priority == 40 && self.preview.1 > now {
            self.preview.1
        } else if matches!(self.priority, 47..=52) && self.updated + 12000 > now {
            self.updated + 12000
        } else {
            self.expires
        };
        due.saturating_sub(now).clamp(1, u32::MAX as u64) as u32
    }
    pub fn animation(&self, now: u64) -> &'static str {
        let age = now.saturating_sub(self.updated);
        match self.priority {
            85 | 90 if self.seen => "Idle",
            85 | 90 if age < 3000 => "Attention",
            40 if now < self.preview.1 => self.preview.0,
            47..=52 if age >= 12000 => "Monitoring",
            _ if self.pose == "Typing" && age > 5000 => "Coding",
            _ => self.pose,
        }
    }
    fn work(&mut self, now: u64) {
        let state = match self.tools.last().map(|t| t.1.as_str()).unwrap_or("") {
            "Editing" => ("Editing files", "Typing", 50, 45),
            "Reading" => ("Reading files", "Scanning", 50, 30),
            "Searching" => ("Searching files", "Searching", 50, 30),
            "Research" => ("Looking up information", "Phone", 50, 30),
            "Downloading" => ("Downloading", "Phone", 50, 45),
            "Testing" => ("Running tests", "Testing", 52, 75),
            "Building" => ("Building", "Building", 52, 75),
            "Command" => ("Running a command", "Terminal", 50, 45),
            "Debugging" => ("Debugging", "Debugging", 50, 45),
            "Wiring" => ("Linking changes", "Coding", 50, 45),
            "Welding" => ("Applying changes", "Building", 50, 45),
            "Delegating" => ("Delegating work", "Deploy", 50, 45),
            "Tool" => ("Using a tool", "Phone", 50, 30),
            _ if !self.children.is_empty() => ("Helper agents working", "Monitoring", 48, 75),
            _ => ("Working", "Thinking", 40, 7),
        };
        self.set(now, state)
    }
    fn clear(&mut self) {
        self.tools.clear();
        self.children.clear();
        self.waiting.clear()
    }
    fn accept(&mut self, e: Event, now: u64) {
        if e.stamp < self.started || e.stamp <= self.ended {
            return;
        }
        let kind = e.kind.as_str();
        match kind {
            "SessionEnd" => {
                self.clear();
                return self.set(now, ("Session closed", "Farewell", 15, 3));
            }
            "SessionStart" => {
                if self.priority == 0 {
                    self.set(now, ("Session started", "Salute", 20, 3))
                }
                return;
            }
            "UserPromptSubmit" => {
                self.started = e.stamp;
                self.turn = e.turn;
                self.clear();
                self.closed.clear();
                self.preview = ("", 0);
                self.began = now;
                self.lamp = Lamp::Off;
                return self.work(now);
            }
            _ => {}
        }
        if !e.turn.is_empty() && !self.turn.is_empty() && self.turn != e.turn {
            return;
        }
        if matches!(kind, "Stop" | "StopFailure" | "Interrupt") {
            self.ended = e.stamp;
            self.clear();
            return self.set(
                now,
                match kind {
                    "StopFailure" => ("Turn failed", "Error", 100, 6),
                    "Interrupt" => ("Interrupted", "Brake", 55, 3),
                    _ => ("Turn ended", "Results", 60, 4),
                },
            );
        }
        if self.closed.contains(&e.tool) {
            return;
        }
        if matches!(kind, "PermissionRequest" | "Input") || e.activity == "Input" {
            self.waiting = e.tool;
            self.seen = false;
            return self.set(
                now,
                if kind == "PermissionRequest" {
                    ("Approval requested", "Waiting", 90, 300)
                } else {
                    ("Input requested", "Waiting", 85, 300)
                },
            );
        }
        let failed = matches!(kind, "PostToolUseFailure" | "PermissionDenied");
        let post = failed || kind == "PostToolUse";
        let mut finished = String::new();
        if post || kind == "PreToolUse" {
            if let Some(i) = self.tools.iter().position(|t| t.0 == e.tool) {
                finished = self.tools.remove(i).1
            }
            if post && !e.tool.is_empty() {
                if self.closed.len() > 2048 {
                    self.closed.clear()
                }
                self.closed.insert(e.tool.clone());
            }
            if !post && self.tools.len() < 2048 {
                self.tools.push((e.tool.clone(), e.activity.clone()))
            }
        }
        if kind == "SubagentStart" && self.children.len() < 2048 {
            self.children.insert(e.child.clone());
        }
        if kind == "SubagentStop" {
            self.children.remove(&e.child);
        }
        if matches!(self.priority, 85 | 90)
            && !(post && (self.waiting.is_empty() || self.waiting == e.tool)
                || kind == "PreToolUse" && self.waiting.is_empty())
        {
            return;
        }
        self.waiting.clear();
        let result = match kind {
            _ if failed => (
                "Tool issue",
                if finished == "Testing" {
                    "Failed"
                } else {
                    "Debugging"
                },
                65,
                5,
            ),
            _ if post && finished == "Testing" && e.activity == "Passed" => {
                ("Tests passed", "Passed", 55, 4)
            }
            _ if post && finished == "Downloading" => ("Download returned", "Package", 54, 7),
            "SubagentStart" => ("Deploying helper", "Deploy", 50, 45),
            "SubagentStop" => ("Helper returned", "Report", 54, 4),
            "PreCompact" => ("Compacting context", "Packing", 47, 45),
            _ => return self.work(now),
        };
        self.set(now, result)
    }
}
impl Board {
    pub fn accept(&mut self, e: Event, now: u64) {
        if !matches!(e.source.as_str(), "Codex" | "Claude")
            || e.session.is_empty()
            || e.session.len() > 32
        {
            return;
        }
        let key = (e.source.clone(), e.session.clone());
        let id = e.session.clone();
        if self.rows.len() >= 64 && !self.rows.contains_key(&key) {
            if let Some(k) = self
                .rows
                .iter()
                .min_by_key(|(_, s)| s.updated)
                .map(|(k, _)| k.clone())
            {
                self.rows.remove(&k);
            }
        }
        let session = self.rows.entry(key).or_insert_with(|| {
            let mut s = Session {
                source: e.source.clone(),
                project: e.project.clone(),
                ..Default::default()
            };
            s.set(now, ("Connected", "Idle", 0, 180));
            s
        });
        if e.window != 0 || !e.pids.is_empty() {
            session.window = e.window;
            session.pids = e.pids.clone();
        }
        let (revision, asked) = (session.revision, session.asked);
        let started = e.kind == "UserPromptSubmit" || session.priority == 0;
        session.accept(e, now);
        if session.revision == revision {
            return;
        }
        let mut tell = |news| {
            self.news.push(Item {
                news,
                source: session.source.clone(),
                session: id.clone(),
                project: session.project.clone(),
            })
        };
        match (asked, session.asked) {
            (None, Some(_)) => tell(News::Asked),
            (Some(at), None) => tell(News::Answered(now.saturating_sub(at))),
            _ => {}
        }
        if started && matches!(session.priority, 40..=54) {
            tell(News::Started)
        }
        match (session.detail, session.pose) {
            ("Session closed" | "Interrupted", _) => tell(News::Closed),
            ("Turn ended", _) => {
                session.lamp = Lamp::Green;
                tell(News::Done(now.saturating_sub(session.began)))
            }
            ("Turn failed", _) => {
                session.lamp = Lamp::Red;
                tell(News::TurnFailed)
            }
            ("Tests passed", _) => {
                session.lamp = Lamp::Off;
                tell(News::Passed)
            }
            ("Tool issue", "Failed") => {
                session.lamp = Lamp::Red;
                tell(News::Failed)
            }
            _ => {}
        }
    }
    /// Busy now, without a question for the user.
    pub fn working(&self, source: &str, session: &str) -> bool {
        self.rows
            .get(&(source.into(), session.into()))
            .is_some_and(|s| matches!(s.priority, 40..=54))
    }
    /// The user went to look at a waiting session.
    pub fn seen(&mut self, source: &str, session: &str) {
        if let Some(s) = self.rows.get_mut(&(source.into(), session.into())) {
            s.seen = true
        }
    }
    /// The red, yellow and green button: failed, waiting for the user, and done.
    pub fn lamps(&self) -> [bool; 3] {
        let any = |f: fn(&Session) -> bool| self.rows.values().any(f);
        [
            any(|s| s.lamp == Lamp::Red),
            any(Session::waits),
            any(|s| s.lamp == Lamp::Green),
        ]
    }
    pub fn top(&mut self, now: u64) -> Option<&Session> {
        self.rows.retain(|_, s| {
            if now >= s.expires {
                if s.priority == 0 {
                    return false;
                }
                s.clear();
                s.set(
                    now,
                    (
                        if s.priority == 60 {
                            "Turn ended"
                        } else {
                            "Inactive"
                        },
                        "Idle",
                        0,
                        180,
                    ),
                );
            }
            true
        });
        self.rows
            .values()
            .filter(|s| s.priority > 0)
            .max_by_key(|s| (s.rank(), s.updated))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn event(session: &str, kind: &str, activity: &str, stamp: i64) -> Event {
        Event {
            session: session.into(),
            source: "Claude".into(),
            kind: kind.into(),
            activity: activity.into(),
            stamp,
            tool: "tool".into(),
            ..Default::default()
        }
    }
    #[test]
    fn ordering_and_expiry() {
        let mut board = Board::default();
        board.accept(event("a", "PreToolUse", "Testing", 1), 0);
        board.accept(event("b", "PermissionRequest", "", 2), 1);
        assert_eq!(board.top(2).unwrap().animation(2), "Attention");
        assert_eq!(board.top(4000).unwrap().animation(4000), "Waiting");
        board.accept(event("b", "Stop", "", 3), 4100);
        board.accept(event("b", "PermissionRequest", "", 2), 4101);
        assert_eq!(board.top(4200).unwrap().pose, "Results");
        assert_eq!(board.top(13000).unwrap().animation(13000), "Monitoring");
        board.accept(event("a", "PostToolUse", "Passed", 4), 14000);
        assert_eq!(board.top(14000).unwrap().pose, "Passed");
        assert!(board.top(19000).is_none());
    }
    #[test]
    fn waiting_until_seen_or_answered() {
        let mut b = Board::default();
        let send = |b: &mut Board, kind, activity, tool: &str, stamp, now| {
            let mut e = event("a", kind, activity, stamp);
            e.tool = tool.into();
            b.accept(e, now)
        };
        send(&mut b, "UserPromptSubmit", "", "", 1, 0);
        send(&mut b, "PermissionRequest", "", "1", 2, 1000);
        let s = b.top(31000).unwrap();
        assert_eq!((s.waiting(31000), s.rank()), (Some(30000), 90));
        assert_eq!(b.lamps(), [false, true, false]);
        b.seen("Claude", "a");
        let s = b.top(32000).unwrap();
        assert_eq!((s.waiting(32000), s.rank()), (None, 41));
        assert_eq!(s.animation(32000), "Idle");
        // Another question calls for attention again.
        send(&mut b, "PermissionRequest", "", "2", 3, 33000);
        assert!(b.top(33000).unwrap().waiting(33000).is_some());
        send(&mut b, "PostToolUse", "", "2", 4, 40000);
        send(&mut b, "PreToolUse", "Testing", "3", 5, 41000);
        send(&mut b, "PostToolUseFailure", "", "3", 6, 42000);
        assert_eq!(b.lamps(), [true, false, false]);
        send(&mut b, "Stop", "", "", 7, 60000);
        assert_eq!(b.lamps(), [false, false, true]);
        let news: Vec<_> = b.news.iter().map(|n| n.news).collect();
        assert_eq!(
            news,
            [
                News::Started,
                News::Asked,
                News::Answered(39000),
                News::Failed,
                News::Done(60000)
            ]
        );
    }
    #[test]
    fn reports_test_runs() {
        let mut b = Board::default();
        for (i, kind, activity) in [
            (1, "PreToolUse", "Testing"),
            (2, "PostToolUse", "Passed"),
            (3, "PreToolUse", "Testing"),
            (4, "PostToolUseFailure", ""),
        ] {
            let mut e = event("a", kind, activity, i);
            e.tool = format!("tool {}", (i + 1) / 2);
            b.accept(e, i as u64 * 100);
        }
        let news: Vec<_> = b.news.iter().map(|n| n.news).collect();
        assert_eq!(news, [News::Started, News::Passed, News::Failed]);
    }
    #[test]
    fn repeated_tool_calls_stay_on_screen() {
        for source in ["Codex", "Claude"] {
            let mut board = Board::default();
            for (i, activity) in ["Research", "Downloading", "Tool", "Research"]
                .iter()
                .enumerate()
            {
                let now = i as u64 * 180;
                for (offset, kind) in [(0, "PreToolUse"), (20, "PostToolUse")] {
                    let mut e = event("a", kind, activity, (now + offset + 1) as i64);
                    e.source = source.into();
                    e.tool = format!("call-{i}");
                    board.accept(e, now + offset);
                    let name = board.top(now + offset).unwrap().animation(now + offset);
                    let expected = if offset > 0 && *activity == "Downloading" {
                        "Package"
                    } else {
                        "Phone"
                    };
                    assert_eq!(name, expected);
                    assert!(crate::reactions::index(name).unwrap() < crate::travel::FETCH);
                }
            }
            assert_eq!(board.top(2000).unwrap().animation(2000), "Phone");
            assert_eq!(board.top(4000).unwrap().animation(4000), "Thinking");
            assert!(board.top(8000).is_none());
        }
    }
    #[test]
    fn fast_edit_stays_visible() {
        let mut b = Board::default();
        b.accept(event("a", "PreToolUse", "Editing", 1), 0);
        b.accept(event("a", "PostToolUse", "", 2), 20);
        assert_eq!(b.top(100).unwrap().animation(100), "Typing");
        assert_eq!(b.top(2300).unwrap().animation(2300), "Thinking");
    }
}
