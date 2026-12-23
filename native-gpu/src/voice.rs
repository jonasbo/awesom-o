//! What he says. Every robot line carries the same facts as its plain one.
pub const VOICES: [&str; 3] = ["Robot", "Plain", "Off"];

pub struct Random(u64);
impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 11
    }
    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[(self.next() % list.len() as u64) as usize]
    }
}

/// What a line is about. `who` is the agent and `place` its project folder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Topic<'a> {
    /// An agent waits. The last number is how impatient he is, from 0 to 3.
    Waiting(bool, u8),
    Done,
    TurnFailed,
    TestsPassed,
    TestsFailed,
    Funeral(u32),
    Streak(u32),
    /// Percent used and the local time of the reset.
    Limit(u32, &'a str),
    Mail,
    Meeting(u32),
    Battery,
    Health(&'a str),
    FocusStart(u32),
    FocusStop,
    FocusDone(u32),
    Nag,
    BreakOver,
    Poke,
    HeadOff,
}

fn time(minutes: u32) -> String {
    if minutes == 1 {
        "1 minute".into()
    } else {
        format!("{minutes} minutes")
    }
}

fn plain(topic: Topic) -> String {
    match topic {
        Topic::Waiting(true, _) => "{who} needs approval in {place}.".into(),
        Topic::Waiting(false, _) => "{who} has a question in {place}.".into(),
        Topic::Done => "{who} is done in {place}.".into(),
        Topic::TurnFailed => "{who} stopped with an error in {place}.".into(),
        Topic::TestsPassed => "Tests passed in {place}.".into(),
        Topic::TestsFailed => "Tests failed in {place}.".into(),
        Topic::Funeral(n) => format!("Tests failed {n} times in a row in {{place}}."),
        Topic::Streak(n) => format!("{n} test runs passed in a row in {{place}}."),
        Topic::Limit(p, at) => format!("{{who}} has used {p}% of its limit. It resets {at}."),
        Topic::Mail => "New mail.".into(),
        Topic::Meeting(m) => format!("A meeting starts within {}.", time(m)),
        Topic::Battery => "The battery is low.".into(),
        Topic::Health(what) => format!("Health check failed: {what}"),
        Topic::FocusStart(m) => format!("Focus timer: {}.", time(m)),
        Topic::FocusStop => "Focus timer stopped.".into(),
        Topic::FocusDone(m) => format!("{} are over. Take a break.", time(m)),
        Topic::Nag => "Your break has started.".into(),
        Topic::BreakOver => "The break is over.".into(),
        Topic::Poke | Topic::HeadOff => String::new(),
    }
}

fn robot(topic: Topic, random: &mut Random) -> String {
    let lines: &[&str] = match topic {
        Topic::Waiting(true, 0) => &[
            "{who} needs approval in {place}. I would press the button, but these are mittens.",
            "{who} needs approval in {place}. Please advise, human.",
            "Beep. {who} needs approval in {place}.",
        ],
        Topic::Waiting(false, 0) => &[
            "{who} has a question in {place}. I do not know the answer. I am cardboard.",
            "{who} has a question in {place}. Please use your human brain.",
        ],
        Topic::Waiting(_, 1) => &[
            "{who} is still waiting in {place}. I am still waving.",
            "Reminder: {who} waits in {place}. My arm is getting tired.",
        ],
        Topic::Waiting(_, 2) => &[
            "Knock knock. It is {who}, from {place}.",
            "I am knocking on the glass. {who} needs you in {place}.",
        ],
        Topic::Waiting(..) => &[
            "I made a sign. It is about {who} in {place}.",
            "{who} in {place} has started to question its purpose.",
        ],
        Topic::Done => &[
            "{who} is done in {place}. You may take the credit.",
            "{who} is done in {place}. I supervised.",
            "{who} is done in {place}. Beep of approval.",
            "{place} is done. {who} would like a sticker.",
        ],
        Topic::TurnFailed => &[
            "{who} fell over in {place}. That was not me.",
            "{who} stopped with an error in {place}. Lame.",
        ],
        Topic::TestsPassed => &[
            "Tests passed in {place}. I am as surprised as you.",
            "Tests passed in {place}. Do not touch anything.",
            "Tests passed in {place}. My gauge is tingling.",
        ],
        Topic::TestsFailed => &[
            "Tests failed in {place}. Have you tried more tape?",
            "Tests failed in {place}. Lame.",
            "Tests failed in {place}. I blame the weather.",
        ],
        Topic::Funeral(_) => &[
            "{n} failures in a row in {place}. We are gathered here today.",
            "{n} failures in a row in {place}. It compiled once. We will remember that.",
        ],
        Topic::Streak(_) => &[
            "{n} passing runs in a row in {place}. I have put on a cape.",
            "{n} passes in a row in {place}. Not all heroes wear plastic.",
        ],
        Topic::Limit(p, _) if p >= 95 => &[
            "{who} has used {n}% of its limit. So sleepy. It resets {at}.",
            "{who} is at {n}%. Speak slowly and use small words until {at}.",
        ],
        Topic::Limit(..) => &[
            "{who} has used {n}% of its limit. My needle is nervous. It resets {at}.",
            "{who} is at {n}% of its limit. Maybe skip the please and thank you until {at}.",
        ],
        Topic::Mail => &[
            "New mail. It is probably not for me.",
            "New mail. I licked the stamp.",
        ],
        Topic::Meeting(_) => &[
            "A meeting starts within {m}. It could have been a beep.",
            "A meeting starts within {m}. Please put on a face.",
        ],
        Topic::Battery => &["The battery is low. Feed the laptop."],
        Topic::Health(_) => &["Something is down, and for once it is not my antenna: {at}"],
        Topic::FocusStart(_) => &[
            "{m} of focus. I will type importantly beside you.",
            "{m} of focus. I will be very quiet. Starting now.",
        ],
        Topic::FocusStop => &["Focus timer stopped. I will tell nobody."],
        Topic::FocusDone(_) => &[
            "{m} are over. Please go and move your legs. I only have feet.",
            "{m} are over. Stand up, human. Drink a water.",
        ],
        Topic::Nag => &[
            "You are still typing. I can hear it.",
            "This is a break. You are doing it wrong.",
            "Step away from the keyboard, human.",
        ],
        Topic::BreakOver => &["The break is over. I missed you a normal amount."],
        Topic::Poke => &[
            "Please do not poke the robot.",
            "That tickles my corrugation.",
            "Poke registered. Complaint filed.",
        ],
        Topic::HeadOff => &[
            "I am a real robot. You saw nothing.",
            "That was a scheduled head maintenance.",
            "There is nobody in here. Beep. Boop.",
        ],
    };
    let line = random.pick(lines);
    let (n, m, at) = match topic {
        Topic::Funeral(n) | Topic::Streak(n) => (n, 0, ""),
        Topic::Limit(n, at) => (n, 0, at),
        Topic::Meeting(m) | Topic::FocusStart(m) | Topic::FocusDone(m) => (0, m, ""),
        Topic::Health(what) => (0, 0, what),
        _ => (0, 0, ""),
    };
    line.replace("{n}", &n.to_string())
        .replace("{m}", &time(m))
        .replace("{at}", at)
}

/// The line for a topic, or nothing when he is off or the plain voice has nothing to report.
pub fn line(voice: &str, topic: Topic, who: &str, place: &str, random: &mut Random) -> String {
    let text = match voice {
        "Off" => return String::new(),
        "Plain" => plain(topic),
        _ => robot(topic, random),
    };
    text.replace("{who}", who).replace(
        "{place}",
        if place.is_empty() { "a project" } else { place },
    )
}

/// A film idea. Most of them star Adam Sandler.
pub fn pitch(random: &mut Random) -> String {
    let star = if random.next() % 5 < 4 {
        "Adam Sandler"
    } else {
        random.pick(&["A golden retriever", "A cardboard robot", "Your printer"])
    };
    let role = random.pick(&[
        "is a lifeguard who is afraid of soup",
        "inherits a haunted car wash",
        "is, like, in love with a coconut",
        "must coach a team of penguins at ice hockey",
        "wakes up as a printer, and nobody notices",
        "is a detective who only solves crimes at lunch",
        "is trapped in a meeting that never ends",
        "swaps bodies with his own backpack",
        "is a wizard, but only for parking spaces",
        "has to marry a lighthouse to save the town",
    ]);
    let twist = random.pick(&[
        "Then it turns out the dog did it.",
        "Then there is a big race.",
        "Then he learns about friendship.",
        "Then everybody dances.",
        "Then the same thing happens again, but on a boat.",
        "Then his dad says he is proud.",
    ]);
    let title = random.pick(&[
        "Punch-Drunk Printer",
        "Soup Season",
        "The Longest Lunch",
        "Big Backpack",
        "Grown Ups in a Box",
        "Merge Conflict",
        "Click Again",
        "Mostly Coconut",
    ]);
    format!("Movie idea. {star} {role}. {twist} It is called \"{title}\".")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn robot_lines_keep_the_facts() {
        let mut random = Random::new(7);
        let mut topics = vec![
            Topic::Done,
            Topic::TurnFailed,
            Topic::TestsPassed,
            Topic::TestsFailed,
            Topic::Funeral(3),
            Topic::Streak(10),
            Topic::Limit(80, "at 14:20"),
            Topic::Limit(96, "at 14:20"),
            Topic::Mail,
            Topic::Meeting(5),
            Topic::Battery,
            Topic::Health("example.com"),
            Topic::FocusStart(25),
            Topic::FocusStop,
            Topic::FocusDone(25),
            Topic::Nag,
            Topic::BreakOver,
            Topic::Poke,
            Topic::HeadOff,
        ];
        for level in 0..4 {
            topics.push(Topic::Waiting(true, level));
            topics.push(Topic::Waiting(false, level));
        }
        for topic in topics {
            let facts = plain(topic);
            for _ in 0..40 {
                let text = line("Robot", topic, "Claude", "meritax", &mut random);
                assert!(!text.is_empty() && !text.contains(['{', '}']), "{text}");
                assert!(text.chars().count() < 110, "{text}");
                for (key, value) in [("{who}", "Claude"), ("{place}", "meritax")] {
                    assert!(!facts.contains(key) || text.contains(value), "{text}");
                }
                for number in ["3", "10", "80", "96", "25", "14:20", "example.com"] {
                    assert!(!facts.contains(number) || text.contains(number), "{text}");
                }
            }
            assert!(!line("Plain", topic, "Claude", "meritax", &mut random).contains('{'));
            assert!(line("Off", topic, "Claude", "meritax", &mut random).is_empty());
        }
    }
    #[test]
    fn pitches_vary() {
        let mut random = Random::new(3);
        let all: std::collections::HashSet<_> = (0..200).map(|_| pitch(&mut random)).collect();
        assert!(all.len() > 150);
        assert!(all.iter().filter(|p| p.contains("Adam Sandler")).count() > 100);
        assert!(all.iter().all(|p| p.chars().count() < 170));
    }
}
