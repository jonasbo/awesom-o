//! The morning briefing: meetings, pull requests and what the agents left unfinished.
use crate::{
    outlook,
    stats::{Left, State},
};
use serde_json::Value;
use std::{
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
};
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// About one line of his bubble.
const WIDTH: usize = 32;

#[derive(Clone, Default)]
pub struct Pulls {
    /// Repository, number and title.
    pub mine: Vec<(String, u64, String)>,
    pub count: u64,
    pub reviews: u64,
}
/// None is a source that did not answer.
#[derive(Clone, Default)]
pub struct Facts {
    pub meetings: Option<Vec<(u32, String)>>,
    pub pulls: Option<Pulls>,
}
pub enum Fact {
    Meetings(Option<Vec<(u32, String)>>),
    Pulls(Option<Pulls>),
}
/// Asks all sources at once. The channel closes after the last answer.
pub fn collect() -> Receiver<Fact> {
    let (tx, rx) = mpsc::channel();
    let other = tx.clone();
    thread::spawn(move || tx.send(Fact::Meetings(outlook::today())));
    thread::spawn(move || other.send(Fact::Pulls(pulls())));
    rx
}
/// Searches with the GitHub tool, which has its own sign-in.
fn search(who: &str) -> Option<Value> {
    let query = format!("q=is:pr is:open archived:false {who}:@me");
    let out = Command::new("gh")
        .args(["api", "-X", "GET", "search/issues", "-f", &query])
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    serde_json::from_slice(&out.stdout)
        .ok()
        .filter(|_| out.status.success())
}
fn pulls() -> Option<Pulls> {
    parse(&search("author")?, &search("review-requested")?)
}
fn parse(mine: &Value, reviews: &Value) -> Option<Pulls> {
    Some(Pulls {
        count: mine["total_count"].as_u64()?,
        reviews: reviews["total_count"].as_u64()?,
        mine: mine["items"]
            .as_array()?
            .iter()
            .filter_map(|p| {
                let repo = p["repository_url"].as_str()?.rsplit('/').next()?;
                Some((
                    repo.into(),
                    p["number"].as_u64()?,
                    p["title"].as_str()?.into(),
                ))
            })
            .collect(),
    })
}
fn short(line: String) -> String {
    let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= WIDTH {
        return line;
    }
    let cut: String = line.chars().take(WIDTH - 1).collect();
    format!("{}…", cut.trim_end())
}
fn count(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
/// Adds the first lines, and how many there are more.
fn list(lines: &mut Vec<String>, all: Vec<String>, total: usize, most: usize) {
    // One more line is as long as "and 1 more".
    let shown = if total == most + 1 { total } else { most };
    let before = lines.len();
    lines.extend(all.into_iter().take(shown).map(short));
    let rest = total.saturating_sub(lines.len() - before);
    if rest > 0 {
        lines.push(format!("and {rest} more"))
    }
}
fn left(l: &Left) -> String {
    let (who, place) = (&l.source, &l.project);
    match l.state {
        State::Asked => format!("{place}: {who} waits for you"),
        State::Failed => format!("{place}: {who} hit an error"),
        State::Tests => format!("{place}: {who}'s tests fail"),
        State::Working => format!("{place}: {who} is not done"),
    }
}
/// None if there is nothing to tell. If the user asked for it, it also tells what is missing.
pub fn text(facts: &Facts, open: &[Left], robot: bool, asked: bool) -> Option<String> {
    let mut lines = vec![];
    match &facts.meetings {
        Some(all) if !all.is_empty() => {
            lines.push(count(all.len() as u64, "meeting today:", "meetings today:"));
            let all: Vec<_> = all
                .iter()
                .map(|(at, title)| format!("{:02}:{:02} {title}", at / 60, at % 60))
                .collect();
            let total = all.len();
            list(&mut lines, all, total, 4)
        }
        Some(_) if asked => lines.push("No more meetings today.".into()),
        None if asked => lines.push("Meetings: open classic Outlook first.".into()),
        _ => {}
    }
    let gap = |lines: &mut Vec<String>| {
        if !lines.is_empty() {
            lines.push(String::new())
        }
    };
    if facts
        .pulls
        .as_ref()
        .map_or(asked, |p| asked || p.count + p.reviews > 0)
    {
        gap(&mut lines)
    }
    match &facts.pulls {
        Some(p) => {
            if p.count > 0 {
                lines.push(count(p.count, "open pull request:", "open pull requests:"));
                let mine = p
                    .mine
                    .iter()
                    .map(|(repo, number, title)| format!("{repo} #{number} {title}"))
                    .collect();
                list(&mut lines, mine, p.count as usize, 3)
            }
            if p.reviews > 0 {
                lines.push(count(
                    p.reviews,
                    "waits for your review",
                    "wait for your review",
                ))
            }
            if asked && p.count + p.reviews == 0 {
                lines.push("No open pull requests.".into())
            }
        }
        None if asked => lines.push("Pull requests: install gh and run gh auth login.".into()),
        None => {}
    }
    if !open.is_empty() {
        gap(&mut lines);
        lines.push("Left unfinished:".into());
        list(&mut lines, open.iter().map(left).collect(), open.len(), 3)
    }
    if lines.is_empty() {
        return None;
    }
    lines.insert(
        0,
        match (robot, asked) {
            (true, _) => "Beep. Your day, human:",
            (_, true) => "Your day:",
            _ => "Good morning.",
        }
        .into(),
    );
    Some(lines.join("\n"))
}
/// What he kept to himself during a call.
pub fn missed(turns: u32, waiting: &[&Left], alarms: &[String]) -> String {
    let mut lines = vec!["During your call:".to_string()];
    if turns > 0 {
        lines.push(count(
            turns as u64,
            "agent turn finished",
            "agent turns finished",
        ))
    }
    list(
        &mut lines,
        waiting.iter().map(|l| left(l)).collect(),
        waiting.len(),
        3,
    );
    for what in alarms.iter().take(3) {
        lines.push(format!("{what} needs a look"))
    }
    lines.join("\n")
}
#[cfg(test)]
mod tests {
    use super::*;
    fn open(state: State) -> Left {
        Left {
            source: "Claude".into(),
            project: "meritax".into(),
            state,
            ..Default::default()
        }
    }
    #[test]
    fn tells_the_day() {
        let mine = serde_json::json!({"total_count": 6, "items": [
            {"repository_url": "https://api.github.com/repos/me/awesom-o", "number": 2, "title": "Speech, shows and a very long title indeed"},
            {"repository_url": "https://api.github.com/repos/me/swiftbox", "number": 7, "title": "Fix"}
        ]});
        let pulls = parse(&mine, &serde_json::json!({"total_count": 1, "items": []}));
        assert!(parse(&serde_json::json!({"message": "Bad credentials"}), &mine).is_none());
        let facts = Facts {
            meetings: Some(vec![(570, "Stand-up".into()), (840, "".into())]),
            pulls,
        };
        assert_eq!(
            text(&facts, &[open(State::Asked)], false, false).unwrap(),
            "Good morning.\n2 meetings today:\n09:30 Stand-up\n14:00\n\n6 open pull requests:\nawesom-o #2 Speech, shows and a…\nswiftbox #7 Fix\nand 4 more\n1 waits for your review\n\nLeft unfinished:\nmeritax: Claude waits for you"
        );
    }
    #[test]
    fn silent_without_news() {
        let quiet = Facts {
            meetings: Some(vec![]),
            pulls: Some(Pulls::default()),
        };
        assert_eq!(text(&quiet, &[], true, false), None);
        assert_eq!(text(&Facts::default(), &[], true, false), None);
        assert!(text(&quiet, &[], false, true)
            .unwrap()
            .contains("No open pull requests."));
        assert!(text(&Facts::default(), &[], false, true)
            .unwrap()
            .contains("gh auth login"));
    }
    #[test]
    fn long_lists_and_calls() {
        let mut lines = vec![];
        let names = |n: usize| (0..n).map(|i| i.to_string()).collect::<Vec<_>>();
        list(&mut lines, names(4), 4, 3);
        assert_eq!(lines.len(), 4);
        lines.clear();
        list(&mut lines, names(6), 6, 3);
        assert_eq!(lines, ["0", "1", "2", "and 3 more"]);
        assert_eq!(
            missed(2, &[&open(State::Asked)], &["example.com (HTTP 503)".into()]),
            "During your call:\n2 agent turns finished\nmeritax: Claude waits for you\nexample.com (HTTP 503) needs a look"
        );
    }
}
