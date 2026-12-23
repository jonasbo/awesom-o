//! His head: decides what he says and when he puts on a show.
use crate::{
    ask,
    board::{Board, Item, News},
    briefing::{self, Fact, Facts},
    desktop, stats, usage,
    voice::{self, Random, Topic},
};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::mpsc::{Receiver, TryRecvError},
};
use windows::Win32::{
    System::SystemInformation::{GetLocalTime, GetTickCount},
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        Shell::{SHQueryUserNotificationState, QUNS_ACCEPTS_NOTIFICATIONS},
    },
};

const SECOND: u64 = 1000;
const MINUTE: u64 = 60 * SECOND;
/// Turns that end sooner than this are not worth a remark.
const SHORT: u64 = 20 * SECOND;
/// The briefing goes on without a source that takes longer.
const PATIENCE: u64 = 12 * SECOND;
/// Minutes since midnight: the morning is from five to noon.
const MORNING: std::ops::Range<u32> = 300..720;
/// Days that he remembers unfinished work.
const MEMORY: usize = 5;

pub enum Request {
    Poke,
    Seen(String, String),
    Focus(u32),
    Report,
    Pitch,
    Briefing,
    Ask(String),
}
thread_local! {
    static REQUESTS: RefCell<Vec<Request>> = const { RefCell::new(Vec::new()) };
    static FOCUS: RefCell<Option<u64>> = const { RefCell::new(None) };
}
pub fn request(r: Request) {
    REQUESTS.with_borrow_mut(|list| list.push(r))
}
pub fn requested() -> bool {
    REQUESTS.with_borrow(|list| !list.is_empty())
}
/// Minutes left on the focus timer, for the menu.
pub fn focus_left() -> Option<u64> {
    FOCUS.with_borrow(|left| left.map(|ms| ms.div_ceil(MINUTE)))
}

/// The world around him. Tests make their own.
#[derive(Clone)]
pub struct Moment {
    pub now: u64,
    pub date: String,
    /// Minutes since midnight.
    pub clock: u32,
    /// Milliseconds since the last key press or mouse movement.
    pub away: u64,
    /// A game, a presentation or a full-screen app.
    pub busy: bool,
    /// He stepped aside for a call.
    pub aside: bool,
}
impl Moment {
    pub fn read(now: u64) -> Self {
        let aside = desktop::aside();
        unsafe {
            let time = GetLocalTime();
            let mut input = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                ..Default::default()
            };
            let away = if GetLastInputInfo(&mut input).as_bool() {
                GetTickCount().wrapping_sub(input.dwTime) as u64
            } else {
                0
            };
            Self {
                now,
                date: format!("{:04}-{:02}-{:02}", time.wYear, time.wMonth, time.wDay),
                clock: time.wHour as u32 * 60 + time.wMinute as u32,
                away,
                busy: aside
                    || SHQueryUserNotificationState()
                        .is_ok_and(|s| s != QUNS_ACCEPTS_NOTIFICATIONS),
                aside,
            }
        }
    }
}
/// What the user chose.
#[derive(Clone)]
pub struct Taste {
    pub voice: String,
    pub quiet: bool,
    pub celebrate: bool,
    pub paused: bool,
    /// Minutes since midnight for the daily report.
    pub report: Option<u32>,
    pub briefing: bool,
}

#[derive(Clone, PartialEq)]
struct Speech {
    text: String,
    until: u64,
    rank: u8,
}
/// The briefing that he prepares.
struct Brief {
    rx: Receiver<Fact>,
    facts: Facts,
    end: u64,
    asked: bool,
}
/// What happened while he was away for a call.
#[derive(Default)]
struct Missed {
    turns: u32,
    asked: Vec<(String, String)>,
    alarms: Vec<String>,
}
enum Timer {
    Off,
    Focus {
        end: u64,
        minutes: u32,
    },
    Break {
        end: u64,
        nag: u64,
        nags: u8,
        rested: bool,
    },
}
pub struct Companion {
    random: Random,
    speech: Option<Speech>,
    show: Option<(&'static str, u64)>,
    waiting: Option<(String, String, u8)>,
    recent: u64,
    /// Passing runs in a row per project, or failing runs if negative.
    runs: HashMap<String, i32>,
    pokes: Vec<u64>,
    timer: Timer,
    warned: HashMap<&'static str, (u64, u32)>,
    chatter: u64,
    aside: bool,
    missed: Missed,
    brief: Option<Brief>,
    talk: ask::Talk,
    /// The question that Claude is answering.
    question: Option<(String, Receiver<ask::Answer>)>,
    answer: fn(String, bool, &str, u32) -> Receiver<ask::Answer>,
    collect: fn() -> Receiver<Fact>,
    /// Meetings from the Microsoft 365 script, in minutes since midnight.
    pub agenda: Vec<u32>,
    pub day: stats::Day,
    dirty: bool,
}
impl Companion {
    pub fn new(seed: u64, day: stats::Day) -> Self {
        let mut random = Random::new(seed);
        let chatter = Self::boredom(&mut random);
        Self {
            random,
            speech: None,
            show: None,
            waiting: None,
            recent: 0,
            runs: HashMap::new(),
            pokes: vec![],
            timer: Timer::Off,
            warned: HashMap::new(),
            chatter,
            aside: false,
            missed: Missed::default(),
            brief: None,
            talk: ask::Talk::default(),
            question: None,
            answer: ask::ask,
            collect: briefing::collect,
            agenda: vec![],
            day,
            dirty: false,
        }
    }
    fn boredom(random: &mut Random) -> u64 {
        (45 + random.next() % 46) * MINUTE
    }
    pub fn focusing(&self) -> bool {
        matches!(self.timer, Timer::Focus { .. })
    }
    /// The words for his speech bubble.
    pub fn words(&self) -> Option<&str> {
        self.speech.as_ref().map(|s| s.text.as_str())
    }
    /// The act he performs, unless something urgent happens.
    pub fn show(&self) -> Option<&'static str> {
        self.show.map(|s| s.0)
    }
    /// How impatient he is about a waiting agent, from 0 to 3.
    pub fn impatience(&self) -> u8 {
        self.waiting.as_ref().map_or(0, |w| w.2)
    }
    /// Takes the counts that must be saved.
    pub fn unsaved(&mut self) -> Option<&stats::Day> {
        std::mem::take(&mut self.dirty).then_some(&self.day)
    }
    /// Milliseconds until he has something to do, for when he sleeps off screen.
    pub fn wake_after(&self, now: u64) -> u32 {
        let due = match self.timer {
            Timer::Focus { end, .. } | Timer::Break { end, .. } => end,
            Timer::Off => u64::MAX,
        };
        if (self.brief.is_some() || self.question.is_some()) && !self.aside {
            return 250;
        }
        if self.aside {
            return 2000;
        }
        // The daily report and the limits have no timer of their own.
        due.saturating_sub(now).clamp(1, MINUTE) as u32
    }
    fn say(&mut self, text: String, rank: u8, now: u64, seconds: u64) {
        if self.aside || text.is_empty() || self.speech.as_ref().is_some_and(|s| s.rank > rank) {
            return;
        }
        self.speech = Some(Speech {
            text,
            until: now + seconds * SECOND,
            rank,
        });
        if std::mem::take(&mut self.recent) != 0 {
            crate::panel::talk_about(None)
        }
    }
    fn tell(&mut self, taste: &Taste, topic: Topic, at: (&str, &str), rank: u8, now: u64) {
        let text = voice::line(&taste.voice, topic, at.0, at.1, &mut self.random);
        // About three words a second, after a moment to notice it.
        let seconds = 3 + text.split_whitespace().count() as u64 / 3;
        self.say(text, rank, now, seconds.max(5))
    }
    fn act(&mut self, name: &'static str, now: u64, ms: u64) {
        if !self.aside {
            self.show = Some((name, now + ms))
        }
    }
    fn hear(&mut self, item: Item, taste: &Taste, now: u64) {
        let at = (item.source.as_str(), item.project.as_str());
        let calm = taste.paused || self.focusing() || self.aside;
        self.day.follow(&item);
        match item.news {
            News::Started | News::Closed => {}
            News::Asked => {
                self.day.waits += 1;
                if self.aside {
                    self.missed
                        .asked
                        .push((item.source.clone(), item.session.clone()))
                }
            }
            News::Answered(ms) => self.day.waited_seconds += ms / SECOND,
            News::Done(ms) => {
                self.day.turns += 1;
                self.missed.turns += self.aside as u32;
                if !calm && ms >= SHORT {
                    self.tell(taste, Topic::Done, at, 1, now);
                    self.recent = now + 20 * SECOND;
                    crate::panel::talk_about(Some((item.source.clone(), item.session.clone())));
                }
            }
            News::TurnFailed if !calm => self.tell(taste, Topic::TurnFailed, at, 1, now),
            News::TurnFailed => {}
            News::Passed => {
                self.day.passed += 1;
                let run = self.runs.entry(item.project.clone()).or_default();
                let recovered = *run < 0;
                *run = (*run).max(0) + 1;
                let run = *run as u32;
                if calm {
                } else if taste.celebrate && (matches!(run, 10 | 25) || run % 50 == 0) {
                    self.act("Hero", now, 7 * SECOND);
                    self.tell(taste, Topic::Streak(run), at, 1, now)
                } else if recovered || run == 1 {
                    self.tell(taste, Topic::TestsPassed, at, 1, now)
                }
            }
            News::Failed => {
                self.day.failed += 1;
                let run = self.runs.entry(item.project.clone()).or_default();
                *run = (*run).min(0) - 1;
                let run = run.unsigned_abs();
                if calm {
                } else if run % 3 == 0 {
                    self.act("Funeral", now, 8 * SECOND);
                    self.tell(taste, Topic::Funeral(run), at, 1, now)
                } else if run == 1 {
                    self.tell(taste, Topic::TestsFailed, at, 1, now)
                }
            }
        }
        self.dirty = true;
    }
    /// Remarks about a desktop alert.
    pub fn alert(&mut self, action: &str, what: &str, lead: u32, taste: &Taste, now: u64) {
        if self.aside && action == "Alarm" {
            self.missed.alarms.push(what.into())
        }
        let topic = match action {
            "Mail" => Topic::Mail,
            "Meeting" => Topic::Meeting(lead),
            "Warning" => Topic::Battery,
            "Alarm" => Topic::Health(what),
            _ => return,
        };
        self.tell(taste, topic, ("", ""), 2, now)
    }
    /// Sends a question to Claude. The answer to the user goes before anything else he says.
    fn ask(&mut self, question: String, m: &Moment, robot: bool) {
        if self.question.is_some() {
            return self.say("One question at a time, please.".into(), 4, m.now, 5);
        }
        let prompt = self.talk.prompt(&question, m.now);
        self.question = Some((question, (self.answer)(prompt, robot, &m.date, m.clock)));
        self.act("Thinking", m.now, 95 * SECOND);
        let text = if robot {
            "Beep. Computing…"
        } else {
            "Thinking…"
        };
        self.say(text.into(), 4, m.now, 95)
    }
    fn hear_answer(&mut self, now: u64) {
        // During a call the answer waits.
        let Some((question, rx)) = self.question.as_ref().filter(|_| !self.aside) else {
            return;
        };
        let answer = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(_) => Err("I lost the answer.".into()),
            Ok(answer) => answer,
        };
        if let Ok(text) = &answer {
            self.talk.remember(question, text, now)
        }
        self.question = None;
        if self.show.is_some_and(|s| s.0 == "Thinking") {
            self.show = None
        }
        let text = answer.unwrap_or_else(|error| error);
        // Time to notice it and to read it calmly.
        let seconds = 8 + text.split_whitespace().count() as u64 / 2;
        desktop::wake();
        self.say(text, 4, now, seconds)
    }
    fn obey(&mut self, request: Request, board: &mut Board, taste: &Taste, m: &Moment) {
        let now = m.now;
        match request {
            Request::Poke => {
                self.pokes.retain(|at| at + 4 * SECOND > now);
                self.pokes.push(now);
                if self.pokes.len() >= 5 {
                    self.pokes.clear();
                    self.act("Slip", now, 3600);
                    self.tell(taste, Topic::HeadOff, ("", ""), 1, now)
                } else if self.pokes.len() == 3 {
                    self.tell(taste, Topic::Poke, ("", ""), 0, now)
                }
            }
            Request::Seen(source, session) => {
                board.seen(&source, &session);
                self.recent = 0;
                crate::panel::talk_about(None)
            }
            Request::Focus(0) => {
                if self.focusing() {
                    self.tell(taste, Topic::FocusStop, ("", ""), 1, now)
                }
                self.timer = Timer::Off
            }
            Request::Focus(minutes) => {
                self.timer = Timer::Focus {
                    end: now + minutes as u64 * MINUTE,
                    minutes,
                };
                self.tell(taste, Topic::FocusStart(minutes), ("", ""), 1, now)
            }
            Request::Report => self.report(taste, now),
            Request::Pitch => self.pitch(now),
            Request::Briefing => self.prepare(true, now),
            Request::Ask(question) => self.ask(question, m, taste.voice == "Robot"),
        }
    }
    fn report(&mut self, taste: &Taste, now: u64) {
        self.act("Presenting", now, 14 * SECOND);
        // An answer to the user, so also when his voice is off.
        self.say(self.day.report(taste.voice == "Robot"), 2, now, 14)
    }
    fn prepare(&mut self, asked: bool, now: u64) {
        self.brief = Some(Brief {
            rx: (self.collect)(),
            facts: Facts::default(),
            end: now + PATIENCE,
            asked,
        })
    }
    /// Collects the answers, and speaks when they are in and the user has time.
    fn brief(&mut self, m: &Moment, taste: &Taste, board: &Board, free: bool) {
        let Some(b) = &mut self.brief else { return };
        let complete = loop {
            match b.rx.try_recv() {
                Ok(Fact::Meetings(list)) => b.facts.meetings = list,
                Ok(Fact::Pulls(pulls)) => b.facts.pulls = pulls,
                Err(TryRecvError::Empty) => break false,
                Err(TryRecvError::Disconnected) => break true,
            }
        };
        if !(complete || m.now >= b.end) {
            return;
        }
        let asked = b.asked;
        if !asked && !MORNING.contains(&m.clock) {
            self.brief = None;
            return;
        }
        if !(asked || free) {
            return;
        }
        let mut facts = std::mem::take(&mut b.facts);
        self.brief = None;
        if !self.agenda.is_empty() {
            let known = facts.meetings.get_or_insert_default();
            for at in &self.agenda {
                if !known.iter().any(|k| k.0 == *at) {
                    known.push((*at, String::new()))
                }
            }
        }
        if let Some(list) = &mut facts.meetings {
            // One that began five minutes ago can still use a reminder.
            list.retain(|k| k.0 + 5 >= m.clock);
            list.sort()
        }
        let open: Vec<_> = self
            .day
            .left
            .iter()
            .rev()
            .filter(|l| l.told.is_empty() || l.told == m.date)
            // An agent that he sees at work now is not left behind.
            .filter(|l| !board.working(&l.source, &l.session))
            .cloned()
            .collect();
        let Some(text) = briefing::text(&facts, &open, taste.voice == "Robot", asked) else {
            return;
        };
        for l in &mut self.day.left {
            if open.contains(l) {
                l.told = m.date.clone()
            }
        }
        self.dirty = true;
        desktop::wake();
        self.act("Presenting", m.now, 14 * SECOND);
        self.say(text, 2, m.now, 30)
    }
    /// After a call he tells what he kept to himself.
    fn catch_up(&mut self, now: u64) {
        let missed = std::mem::take(&mut self.missed);
        let waiting: Vec<_> = self
            .day
            .left
            .iter()
            .filter(|l| l.state == stats::State::Asked)
            .filter(|l| {
                missed
                    .asked
                    .iter()
                    .any(|a| a.0 == l.source && a.1 == l.session)
            })
            .collect();
        if missed.turns > 0 || !waiting.is_empty() || !missed.alarms.is_empty() {
            let text = briefing::missed(missed.turns, &waiting, &missed.alarms);
            desktop::wake();
            self.say(text, 2, now, 14)
        }
    }
    fn pitch(&mut self, now: u64) {
        let text = voice::pitch(&mut self.random);
        self.act("Idea", now, 2900);
        self.say(text, 0, now, 14)
    }
    fn time(&mut self, m: &Moment, taste: &Taste) {
        let now = m.now;
        match &mut self.timer {
            Timer::Off => {}
            &mut Timer::Focus { end, minutes } if now >= end => {
                let rest = if minutes >= 50 { 10 } else { 5 };
                self.timer = Timer::Break {
                    end: now + rest * MINUTE,
                    nag: now + 90 * SECOND,
                    nags: 0,
                    rested: false,
                };
                self.day.focus_minutes += minutes;
                self.dirty = true;
                desktop::wake();
                self.act("Meeting", now, 4050);
                self.tell(taste, Topic::FocusDone(minutes), ("", ""), 2, now);
                if let Some(s) = &mut self.speech {
                    s.until = s.until.max(now + 20 * SECOND)
                }
            }
            Timer::Focus { .. } => {}
            Timer::Break {
                end,
                nag,
                nags,
                rested,
            } => {
                *rested |= m.away >= MINUTE;
                if now >= *end {
                    let rested = *rested;
                    self.timer = Timer::Off;
                    if rested {
                        self.tell(taste, Topic::BreakOver, ("", ""), 1, now)
                    }
                } else if now >= *nag && !*rested && *nags < 2 && m.away < 5 * SECOND && !m.busy {
                    *nag = now + 90 * SECOND;
                    *nags += 1;
                    self.act("Attention", now, 1200);
                    self.tell(taste, Topic::Nag, ("", ""), 1, now)
                }
            }
        }
    }
    fn limits(&mut self, limit: Option<(&'static str, f64, u64)>, taste: &Taste, now: u64) {
        let Some((agent, used, reset)) = limit else {
            return;
        };
        let level = match used {
            u if u >= 95. => 95,
            u if u >= 80. => 80,
            _ => return,
        };
        let last = self.warned.get(agent).copied().unwrap_or_default();
        if last.0 == reset && last.1 >= level {
            return;
        }
        self.warned.insert(agent, (reset, level));
        if !taste.paused {
            let topic = Topic::Limit(used as u32, &desktop::local_time(reset));
            self.tell(taste, topic, (agent, ""), 2, now)
        }
    }
    pub fn tick(&mut self, m: &Moment, taste: &Taste, board: &mut Board) {
        let now = m.now;
        if self.day.roll(&m.date) {
            // Only work of the last days that he was on.
            let mut days: Vec<_> = self.day.left.iter().map(|l| l.date.clone()).collect();
            days.sort();
            days.dedup();
            if days.len() > MEMORY {
                let first = days[days.len() - MEMORY].clone();
                self.day.left.retain(|l| l.date >= first)
            }
            self.dirty = true
        }
        if m.aside && !self.aside {
            self.speech = None;
            self.show = None
        }
        self.aside = m.aside;
        if self.speech.as_ref().is_some_and(|s| s.until <= now) {
            self.speech = None
        }
        if self.show.is_some_and(|s| s.1 <= now) {
            self.show = None
        }
        if self.recent != 0 && self.recent <= now {
            self.recent = 0;
            crate::panel::talk_about(None)
        }
        for item in std::mem::take(&mut board.news) {
            self.hear(item, taste, now)
        }
        for request in REQUESTS.take() {
            self.obey(request, board, taste, m)
        }
        self.hear_answer(now);
        self.time(m, taste);
        FOCUS.set(match self.timer {
            Timer::Focus { end, .. } => Some(end.saturating_sub(now)),
            _ => None,
        });
        if !self.aside {
            self.limits(usage::top(), taste, now)
        }
        // A waiting agent has the last word until someone answers.
        let waiting = board
            .top(now)
            .filter(|_| !taste.paused && !m.aside)
            .and_then(|s| Some((s, s.waiting(now)?)))
            .map(|(s, ms)| {
                let level = match ms / SECOND {
                    _ if taste.quiet => 0,
                    0..30 => 0,
                    30..60 => 1,
                    60..120 => 2,
                    _ => 3,
                };
                (s.source.clone(), s.project.clone(), level, s.priority == 90)
            });
        match waiting {
            Some((who, place, level, approval)) => {
                let same = self
                    .waiting
                    .as_ref()
                    .is_some_and(|w| w.0 == who && w.1 == place && w.2 == level);
                let answering = self.speech.as_ref().is_some_and(|s| s.rank == 4);
                // After an answer he comes back to it.
                if !answering && (!same || self.speech.is_none()) {
                    self.speech = None;
                    self.tell(
                        taste,
                        Topic::Waiting(approval, level),
                        (&who, &place),
                        3,
                        now,
                    );
                    self.waiting = Some((who, place, level));
                }
                // It stays until the wait is over, also when ticks come late.
                if let Some(s) = self.speech.as_mut().filter(|s| s.rank == 3) {
                    s.until = u64::MAX
                }
            }
            None => {
                if self.waiting.take().is_some()
                    && self.speech.as_ref().is_some_and(|s| s.rank == 3)
                {
                    self.speech = None
                }
            }
        }
        let present = m.away < MINUTE && !m.busy;
        let free = present && self.speech.is_none() && self.waiting.is_none();
        if free {
            self.catch_up(now)
        }
        if free
            && taste.briefing
            && !taste.paused
            && !self.day.briefed
            && MORNING.contains(&m.clock)
        {
            self.day.briefed = true;
            self.dirty = true;
            if self.brief.is_none() {
                self.prepare(false, now)
            }
        }
        let free = free && self.speech.is_none();
        self.brief(m, taste, board, free);
        let free = free && self.speech.is_none();
        if let Some(at) = taste.report {
            // Not hours later, when he starts in the evening.
            if free && !self.day.reported && !self.day.empty() && (at..at + 180).contains(&m.clock)
            {
                self.day.reported = true;
                self.dirty = true;
                desktop::wake();
                self.report(taste, now);
                return;
            }
        }
        if now >= self.chatter {
            self.chatter = now + Self::boredom(&mut self.random);
            if free
                && taste.voice == "Robot"
                && !taste.quiet
                && !desktop::hidden()
                && matches!(self.timer, Timer::Off)
                && self.show.is_none()
                && board.top(now).is_none()
            {
                self.pitch(now)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hooks::Event;
    fn moment(now: u64) -> Moment {
        Moment {
            now,
            date: "2026-12-23".into(),
            clock: 600,
            away: 0,
            busy: false,
            aside: false,
        }
    }
    fn taste() -> Taste {
        Taste {
            voice: "Plain".into(),
            quiet: false,
            celebrate: true,
            paused: false,
            report: Some(1020),
            briefing: false,
        }
    }
    fn news(news: News) -> Item {
        Item {
            news,
            source: "Claude".into(),
            session: "a".into(),
            project: "meritax".into(),
        }
    }
    fn setup() -> (Companion, Board) {
        REQUESTS.take();
        (Companion::new(1, Default::default()), Board::default())
    }
    #[test]
    fn answers_questions_first() {
        let (mut c, mut b) = setup();
        c.answer = |prompt, _, _, _| {
            let (tx, rx) = std::sync::mpsc::channel();
            tx.send(if prompt.contains("fail") {
                Err("No".into())
            } else {
                Ok(format!("<{prompt}>"))
            })
            .unwrap();
            rx
        };
        let ask = Event {
            source: "Claude".into(),
            session: "a".into(),
            project: "meritax".into(),
            kind: "PermissionRequest".into(),
            stamp: 1,
            ..Default::default()
        };
        b.accept(ask, 0);
        request(Request::Ask("Hi".into()));
        c.tick(&moment(0), &taste(), &mut b);
        assert_eq!(c.words(), Some("<Hi>"));
        // Then the agent that waits is next.
        c.tick(&moment(20_000), &taste(), &mut b);
        assert_eq!(c.words(), Some("Claude needs approval in meritax."));
        request(Request::Ask("fail".into()));
        c.tick(&moment(21_000), &taste(), &mut b);
        assert_eq!(c.words(), Some("No"));
        request(Request::Ask("More".into()));
        c.tick(&moment(22_000), &taste(), &mut b);
        let words = c.words().unwrap();
        assert!(words.contains("User: Hi\nYou: <Hi>") && !words.contains("fail"));
    }
    #[test]
    fn thinks_until_the_answer_comes() {
        let (mut c, mut b) = setup();
        c.answer = |_, _, _, _| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::mem::forget(tx);
            rx
        };
        request(Request::Ask("Hi".into()));
        c.tick(&moment(0), &taste(), &mut b);
        assert_eq!(
            (c.words(), c.show(), c.wake_after(0)),
            (Some("Thinking…"), Some("Thinking"), 250)
        );
        request(Request::Ask("Hello?".into()));
        c.tick(&moment(1000), &taste(), &mut b);
        assert_eq!(c.words(), Some("One question at a time, please."));
    }
    #[test]
    fn briefs_once_in_the_morning() {
        let (mut c, mut b) = setup();
        c.collect = || {
            let (tx, rx) = std::sync::mpsc::channel();
            let meetings = vec![(660, "Review".into()), (560, "Past".into())];
            tx.send(Fact::Meetings(Some(meetings))).unwrap();
            rx
        };
        let taste = Taste {
            briefing: true,
            ..taste()
        };
        c.day.roll("2026-12-22");
        b.news.push(news(News::Asked));
        c.tick(
            &Moment {
                date: "2026-12-22".into(),
                clock: 1400,
                ..moment(0)
            },
            &taste,
            &mut b,
        );
        assert!(!c.day.briefed);
        // Nobody is there yet.
        let mut m = moment(1000);
        m.away = 10 * MINUTE;
        c.tick(&m, &taste, &mut b);
        assert!(!c.day.briefed);
        c.agenda = vec![660, 700];
        c.tick(&moment(2000), &taste, &mut b);
        assert!(c.day.briefed);
        assert_eq!(
            (c.words(), c.show()),
            (
                Some("Good morning.\n2 meetings today:\n11:00 Review\n11:40\n\nLeft unfinished:\nmeritax: Claude waits for you"),
                Some("Presenting")
            )
        );
        for now in [40_000, 80_000] {
            c.tick(&moment(now), &taste, &mut b);
            assert_eq!(c.words(), None);
        }
        // It comes again when asked for, but not the next morning.
        request(Request::Briefing);
        c.tick(&moment(90_000), &taste, &mut b);
        assert!(c.words().unwrap().contains("Claude waits"));
        c.agenda.clear();
        let next = Moment {
            date: "2026-12-24".into(),
            ..moment(200_000)
        };
        c.tick(&next, &taste, &mut b);
        assert!(!c.words().unwrap().contains("Claude waits"));
    }
    #[test]
    fn a_slow_source_does_not_stop_the_briefing() {
        let (mut c, mut b) = setup();
        c.collect = || {
            let (tx, rx) = std::sync::mpsc::channel();
            std::mem::forget(tx);
            rx
        };
        request(Request::Briefing);
        c.tick(&moment(0), &taste(), &mut b);
        assert_eq!((c.words(), c.wake_after(0)), (None, 250));
        c.tick(&moment(PATIENCE), &taste(), &mut b);
        assert!(c.words().unwrap().starts_with("Your day:"));
    }
    #[test]
    fn keeps_quiet_during_a_call() {
        let (mut c, mut b) = setup();
        let call = |now| Moment {
            busy: true,
            aside: true,
            ..moment(now)
        };
        b.news.push(news(News::Done(60_000)));
        c.tick(&moment(0), &taste(), &mut b);
        assert!(c.words().is_some());
        c.tick(&call(1000), &taste(), &mut b);
        assert_eq!(c.words(), None);
        for i in 1..=3 {
            b.news.push(news(News::Failed));
            b.news.push(news(News::Done(60_000)));
            c.tick(&call(1000 + i * 1000), &taste(), &mut b);
            assert_eq!((c.words(), c.show()), (None, None));
        }
        c.alert("Alarm", "example.com", 0, &taste(), 5000);
        let ask = Event {
            source: "Claude".into(),
            session: "b".into(),
            project: "swiftbox".into(),
            kind: "PermissionRequest".into(),
            stamp: 1,
            ..Default::default()
        };
        b.accept(ask, 6000);
        c.tick(&call(6000), &taste(), &mut b);
        assert_eq!(
            (c.words(), c.impatience(), c.wake_after(6000)),
            (None, 0, 2000)
        );
        // The open question comes first, then the rest.
        c.tick(&moment(10_000), &taste(), &mut b);
        assert_eq!(c.words(), Some("Claude needs approval in swiftbox."));
        request(Request::Seen("Claude".into(), "b".into()));
        c.tick(&moment(11_000), &taste(), &mut b);
        assert_eq!(c.words(), Some("During your call:\n3 agent turns finished\nswiftbox: Claude waits for you\nexample.com needs a look"));
        c.tick(&moment(60_000), &taste(), &mut b);
        assert_eq!(c.words(), None);
    }
    #[test]
    fn funerals_and_capes() {
        let (mut c, mut b) = setup();
        for i in 1..=3 {
            b.news.push(news(News::Failed));
            c.tick(&moment(i * 1000), &taste(), &mut b);
            assert_eq!(c.show(), (i == 3).then_some("Funeral"));
        }
        assert!(c.words().unwrap().contains("3 times in a row in meritax"));
        for i in 1..=10 {
            b.news.push(news(News::Passed));
            c.tick(&moment(100_000 + i * 1000), &taste(), &mut b);
            assert_eq!(c.show(), (i == 10).then_some("Hero"));
        }
        assert_eq!((c.day.passed, c.day.failed), (10, 3));
        c.tick(&moment(200_000), &taste(), &mut b);
        assert_eq!((c.show(), c.words()), (None, None));
    }
    #[test]
    fn grows_impatient_until_seen() {
        let (mut c, mut b) = setup();
        let ask = Event {
            source: "Claude".into(),
            session: "a".into(),
            project: "meritax".into(),
            kind: "PermissionRequest".into(),
            stamp: 1,
            ..Default::default()
        };
        b.accept(ask, 1000);
        for (now, level) in [(1000, 0), (32_000, 1), (62_000, 2), (122_000, 3)] {
            c.tick(&moment(now), &taste(), &mut b);
            assert_eq!(c.impatience(), level);
            assert_eq!(c.words(), Some("Claude needs approval in meritax."));
        }
        // Short remarks do not push the question away.
        b.news.push(news(News::Done(60_000)));
        c.tick(&moment(123_000), &taste(), &mut b);
        assert!(c.words().unwrap().contains("approval"));
        request(Request::Seen("Claude".into(), "a".into()));
        c.tick(&moment(124_000), &taste(), &mut b);
        assert_eq!((c.words(), c.impatience()), (None, 0));
        assert_eq!((c.day.waits, c.day.turns), (1, 1));
    }
    #[test]
    fn focus_then_break() {
        let (mut c, mut b) = setup();
        request(Request::Focus(25));
        c.tick(&moment(0), &taste(), &mut b);
        assert!(c.focusing());
        assert_eq!(focus_left(), Some(25));
        b.news.push(news(News::Done(60_000)));
        c.tick(&moment(10 * MINUTE), &taste(), &mut b);
        assert_eq!(c.words(), None);
        c.tick(&moment(25 * MINUTE), &taste(), &mut b);
        assert!(!c.focusing());
        assert_eq!((c.show(), c.day.focus_minutes), (Some("Meeting"), 25));
        assert_eq!(c.words(), Some("25 minutes are over. Take a break."));
        c.tick(&moment(27 * MINUTE), &taste(), &mut b);
        assert_eq!(c.words(), Some("Your break has started."));
        let mut away = moment(29 * MINUTE);
        away.away = 2 * MINUTE;
        c.tick(&away, &taste(), &mut b);
        c.tick(&moment(30 * MINUTE), &taste(), &mut b);
        assert_eq!(c.words(), Some("The break is over."));
    }
    #[test]
    fn reports_once_when_you_are_there() {
        let (mut c, mut b) = setup();
        c.tick(&moment(0), &taste(), &mut b);
        c.day.turns = 2;
        let mut m = moment(1000);
        m.clock = 1021;
        m.away = 10 * MINUTE;
        c.tick(&m, &taste(), &mut b);
        assert_eq!(c.show(), None);
        m.away = 0;
        c.tick(&m, &taste(), &mut b);
        assert_eq!(c.show(), Some("Presenting"));
        assert!(c.words().unwrap().contains("2 agent turns finished"));
        assert!(c.unsaved().unwrap().reported);
        m.now = 60_000;
        c.tick(&m, &taste(), &mut b);
        assert_eq!(c.show(), None);
    }
    #[test]
    fn five_pokes_loosen_his_head() {
        let (mut c, mut b) = setup();
        for i in 1..=5 {
            request(Request::Poke);
            c.tick(&moment(i * 500), &taste(), &mut b);
            assert_eq!(c.show(), (i == 5).then_some("Slip"));
        }
        for i in 1..=6 {
            request(Request::Poke);
            c.tick(&moment(100_000 + i * 5000), &taste(), &mut b);
            assert_eq!(c.show(), None);
        }
    }
    #[test]
    fn warns_once_per_level_and_reset() {
        let (mut c, _) = setup();
        for (used, reset, speaks) in [
            (50., 100, false),
            (81., 100, true),
            (90., 100, false),
            (96., 100, true),
            (99., 100, false),
            (82., 200, true),
        ] {
            c.speech = None;
            c.limits(Some(("Claude", used, reset)), &taste(), 0);
            assert_eq!(c.words().is_some(), speaks, "{used}");
        }
    }
}
