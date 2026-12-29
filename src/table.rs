//! The table of choices. It says on or off for functions that exist, and it can never hold a command.
//! It may hold sentences for the instructions of a person. This program shows them and never hands them to an agent.

use crate::category::Category;
use crate::shell;
use crate::text::{Doing, NAME, Result, is_field};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// What stands in place of a command for a way to start Claude Code.
pub const START: &str = "the start of Claude Code";
const FIRST_LINE: &str = "choice-table\t1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub version: String,
    /// An invented table exists for tests and demonstrations only.
    pub invented: bool,
    /// What the table was made from.
    pub from: String,
    /// The day of the newest recording that it knows, as YYYY-MM-DD; nothing when unknown.
    pub recorded: Option<String>,
    /// The most that all shorter commands together can take off a usual whole job, in percent; nothing when unknown.
    pub whole: Option<String>,
    pub switches: Vec<Switch>,
    pub sentences: Vec<Sentence>,
    pub tested: Vec<Tested>,
    /// What a newer program wrote and this one does not know. It never decides about a switch.
    pub notes: Vec<String>,
}

/// A result about a tool that the makers of the table had no description of. It is only told, and never turns anything on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tested {
    pub id: String,
    /// Nothing for a kind of work that this program does not know.
    pub category: Option<Category>,
    /// The name and the version.
    pub tool: String,
    pub function: String,
    pub won: bool,
    pub reason: String,
    pub why: String,
}

/// A text that a person can put into the instructions of an agent, word for word as it was measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    pub id: String,
    pub category: Category,
    pub on: bool,
    pub test: String,
    pub examples: String,
    pub why: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    pub id: String,
    pub category: Category,
    /// What people read in place of the id.
    pub title: Option<String>,
    pub unit_version: String,
    /// The hash or the commit of the tool that was measured.
    pub source: String,
    pub on: bool,
    pub test: String,
    pub examples: String,
    /// The first question of the benchmark that it did not pass, as one word.
    pub reason: String,
    pub why: String,
    /// What a function wins that is on, or that is off and proven on its command alone.
    pub win: Option<Win>,
    /// Only for a function that is off and waits for the yes of the person.
    pub offer: Option<Offer>,
    /// Only for a function that was tested in whole jobs.
    pub right: Option<Right>,
    /// The ways for pasted text that this one did better than, in the same test of whole jobs.
    pub over: Vec<String>,
}

/// How many whole jobs of a test were right with a way and without it, out of the same number on each side.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Right {
    pub test: String,
    pub with: u32,
    pub without: u32,
    pub of: u32,
}

impl Right {
    pub fn in_words(&self) -> String {
        format!("Right: {} of {} whole jobs with it, and {} without it.", self.with, self.of, self.without)
    }

    /// More jobs cannot be right than there were.
    pub fn is_possible(&self) -> bool {
        is_field(&self.test) && !self.test.is_empty() && self.of > 0 && self.with.max(self.without) <= self.of
    }
}

/// A win. While the function is off, it counts only for a person who chose the policy for commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win {
    /// The command and what runs in its place, for people.
    pub command: String,
    pub runs: String,
    /// The change of the output. For text that is handed over it is the price of the whole job.
    pub change: Change,
}

/// A change in percent with its sign, such as -29.7. The typical one is proven, and the switches use only that one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub typical: String,
    /// All examples of the test added up, where a long one weighs more. The benchmark puts this number first.
    pub total: String,
}

impl Change {
    pub fn typical(&self) -> f64 {
        self.typical.parse().unwrap_or_default()
    }

    pub fn total(&self) -> f64 {
        self.total.parse().unwrap_or_default()
    }

    /// The total and the typical change for people, such as `36% less` and `68% less`.
    pub fn in_words(&self) -> [String; 2] {
        [self.total(), self.typical()].map(|percent| {
            let word = if percent > 0.0 { "more" } else { "less" };
            format!("{:.0}% {word}", percent.abs().round())
        })
    }
}

impl Win {
    pub fn is_of_whole_jobs(&self) -> bool {
        self.command.starts_with("pasted ") || self.command == START
    }

    /// The gain as the beginning of a sentence.
    pub fn in_words(&self) -> String {
        let [total, typical] = self.change.in_words();
        if self.is_of_whole_jobs() {
            format!("Whole jobs cost {total}, a typical one {typical}")
        } else {
            format!("{total} to read, a typical output {typical}")
        }
    }
}

/// What whole jobs cost less with a function, and what it leaves out. Nothing turns it on but a person who repeats the loss.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The function in the words of the benchmark. Two ways with the same one are two answers to one question.
    pub function: String,
    pub loss: String,
    /// The change of the price of a whole job.
    pub change: Change,
    pub examples: String,
    /// The jobs that were recorded. The saving holds for these only.
    pub jobs: String,
    pub recording: String,
    /// The test with the whole jobs.
    pub proof: String,
}

impl Offer {
    /// The whole line for a person who takes the loss.
    pub fn yes(&self, id: &str) -> String {
        format!("{NAME} accept {}", shell::quoted(&format!("{id}: {}", self.loss)))
    }
}

impl Tested {
    pub fn verdict(&self) -> &'static str {
        match self.reason.as_str() {
            _ if self.won => "It won. You can install it yourself.",
            "named-loss" => "Whole jobs were cheaper, and it leaves something out.",
            "first-part" | "too-few" | "candidate" => "Not decided yet.",
            _ => "It did not win.",
        }
    }
}

impl Table {
    /// What a tool was tested for, with the name of the test when two tests share the tool and the work.
    pub fn work_of(&self, one: &Tested) -> String {
        let same = |other: &&Tested| other.tool == one.tool && other.function == one.function;
        match one.id.rsplit_once('.') {
            Some((test, _)) if self.tested.iter().filter(same).count() > 1 => {
                format!("{} in the test {test}", one.function)
            }
            _ => one.function.clone(),
        }
    }

    pub fn load(path: &Path) -> Result<Table> {
        let text = std::fs::read_to_string(path).doing(format!("cannot read {}", path.display()))?;
        Table::parse(&text).doing(path.display())
    }

    /// Reads a table. A broken one is refused as a whole.
    pub fn parse(text: &str) -> Result<Table> {
        let broken = |what: &str| format!("this table is broken: {what}");
        let body = text.strip_suffix('\n').ok_or(broken("it does not end with a new line"))?;
        let mut lines = body.split('\n').map(|l| l.split('\t').collect::<Vec<_>>());
        if lines.next().is_none_or(|l| l.join("\t") != FIRST_LINE) {
            return Err(broken("it does not start as a table of this program"));
        }
        let mut one = |name: &str| match lines.next().as_deref() {
            Some([key, value]) if *key == name && !value.is_empty() => Ok((*value).to_string()),
            _ => Err(broken(&format!("the line {name} is missing"))),
        };
        let version = one("version")?;
        let invented = match one("kind")?.as_str() {
            "measured" => false,
            "invented" => true,
            other => return Err(broken(&format!("its kind is {other}"))),
        };
        let from = one("from")?;
        let recorded = Some(one("recorded")?).filter(|day| day != "-");
        if recorded.as_ref().is_some_and(|day| !is_day(day)) {
            return Err(broken("the day of the newest recording is no day"));
        }
        let whole = Some(one("whole")?).filter(|w| w != "-");
        if whole.as_ref().is_some_and(|w| w.parse::<f64>().is_err()) {
            return Err(broken("the most of a whole job is no number"));
        }
        let mut switches: Vec<Switch> = Vec::new();
        let mut sentences: Vec<Sentence> = Vec::new();
        let mut tested: Vec<Tested> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        let category = |title: &str| Category::named(title).map_err(|why| broken(&why));
        while let Some(line) = lines.next() {
            match line.as_slice() {
                ["switch", id, about, unit_version, source, state @ ("on" | "off"), test, examples, reason, why] => {
                    if switches.iter().any(|s| s.id == *id) {
                        return Err(broken(&format!("{id} stands there twice")));
                    }
                    switches.push(Switch {
                        id: (*id).into(),
                        category: category(about)?,
                        title: None,
                        unit_version: (*unit_version).into(),
                        source: (*source).into(),
                        on: *state == "on",
                        test: (*test).into(),
                        examples: (*examples).into(),
                        reason: (*reason).into(),
                        why: (*why).into(),
                        win: None,
                        offer: None,
                        right: None,
                        over: Vec::new(),
                    });
                }
                ["title", id, title] if !title.is_empty() => {
                    let last = switches.last_mut().filter(|s| s.id == *id && s.title.is_none());
                    last.ok_or(broken(&format!("the title of {id} fits no function")))?.title = Some((*title).into());
                }
                ["win", id, command, runs, typical, total] => {
                    let last = switches.last_mut().filter(|s| s.id == *id && s.win.is_none());
                    let change = change(typical, total).filter(|_| [command, runs].iter().all(|w| !w.is_empty()));
                    let Some((last, change)) = last.zip(change) else {
                        return Err(broken(&format!("the win of {id} fits no function")));
                    };
                    let [command, runs] = [command, runs].map(|w| (*w).to_string());
                    last.win = Some(Win { command, runs, change });
                }
                ["loss", id, function, loss, typical, total, examples, jobs, recording, proof] => {
                    let last = switches.last_mut().filter(|s| s.id == *id && !s.on && s.offer.is_none());
                    let change = change(typical, total).filter(|_| line.iter().all(|field| !field.is_empty()));
                    let Some((last, change)) = last.zip(change) else {
                        return Err(broken(&format!("the loss of {id} fits no function that is off")));
                    };
                    last.offer = Some(Offer {
                        function: (*function).into(),
                        loss: (*loss).into(),
                        change,
                        examples: (*examples).into(),
                        jobs: (*jobs).into(),
                        recording: (*recording).into(),
                        proof: (*proof).into(),
                    });
                }
                ["right", id, test, with, without, of] => {
                    let number = |text: &str| text.parse::<u32>().ok();
                    let right = || {
                        let (test, with, without) = ((*test).into(), number(with)?, number(without)?);
                        Some(Right { test, with, without, of: number(of)? }).filter(Right::is_possible)
                    };
                    let last = switches.last_mut().filter(|s| s.id == *id && s.right.is_none());
                    let Some((last, right)) = last.zip(right()) else {
                        return Err(broken(&format!("the right jobs of {id} fit no function")));
                    };
                    last.right = Some(right);
                }
                ["over", id, other] if !other.is_empty() => {
                    let last = switches.last_mut().filter(|s| s.id == *id && s.on);
                    let Some(last) = last.filter(|s| s.id != *other && !s.over.iter().any(|one| one == other)) else {
                        return Err(broken(&format!("what {id} did better than fits no function that is on")));
                    };
                    last.over.push((*other).into());
                }
                ["note", rest @ ..] if !rest.is_empty() => notes.push(rest.join("\t")),
                ["sentence", id, about, state @ ("on" | "off"), test, examples, why, text] if !text.is_empty() => {
                    if sentences.iter().any(|s| s.id == *id) {
                        return Err(broken(&format!("{id} stands there twice")));
                    }
                    sentences.push(Sentence {
                        id: (*id).into(),
                        category: category(about)?,
                        on: *state == "on",
                        test: (*test).into(),
                        examples: (*examples).into(),
                        why: (*why).into(),
                        text: (*text).into(),
                    });
                }
                ["tested", id, about, tool, function, state @ ("won" | "not"), reason, why] => {
                    if tested.iter().any(|t| t.id == *id) {
                        return Err(broken(&format!("{id} stands there twice")));
                    }
                    let category = if *about == "-" { None } else { Some(category(about)?) };
                    let [id, tool, function, reason, why] = [id, tool, function, reason, why].map(|w| (*w).to_string());
                    tested.push(Tested { id, category, tool, function, won: *state == "won", reason, why });
                }
                ["end", count] => {
                    let table = Table { version, invented, from, recorded, whole, switches, sentences, tested, notes };
                    if *count != table.lines().to_string() || lines.next().is_some() {
                        return Err(broken("its end does not fit"));
                    }
                    return Ok(table);
                }
                _ => return Err(broken("a line is not known")),
            }
        }
        Err(broken("its end is missing"))
    }

    pub fn print(&self) -> Result<String> {
        let kind = if self.invented { "invented" } else { "measured" };
        let whole = self.whole.as_deref().unwrap_or("-");
        let recorded = self.recorded.as_deref().unwrap_or("-");
        let mut text = format!(
            "{FIRST_LINE}\nversion\t{}\nkind\t{kind}\nfrom\t{}\nrecorded\t{recorded}\nwhole\t{whole}\n",
            self.version, self.from
        );
        for s in &self.switches {
            let state = if s.on { "on" } else { "off" };
            let fields =
                [&s.id, s.category.title(), &s.unit_version, &s.source, state, &s.test, &s.examples, &s.reason, &s.why];
            if fields.iter().any(|f| !is_field(f)) {
                return Err(format!("{}: a field holds a tab or a new line", s.id));
            }
            text += &format!("switch\t{}\n", fields.join("\t"));
            if let Some(title) = &s.title {
                if !is_field(title) {
                    return Err(format!("{}: a field holds a tab or a new line", s.id));
                }
                text += &format!("title\t{}\t{title}\n", s.id);
            }
            if let Some(w) = &s.win {
                let fields = [&s.id, &w.command, &w.runs, &w.change.typical, &w.change.total].map(String::as_str);
                if fields.iter().any(|f| !is_field(f)) {
                    return Err(format!("{}: a field holds a tab or a new line", s.id));
                }
                text += &format!("win\t{}\n", fields.join("\t"));
            }
            if let Some(r) = &s.right {
                if !r.is_possible() {
                    return Err(format!("{}: more jobs were right than there were", s.id));
                }
                text += &format!("right\t{}\t{}\t{}\t{}\t{}\n", s.id, r.test, r.with, r.without, r.of);
            }
            for other in &s.over {
                if !is_field(other) {
                    return Err(format!("{}: a field holds a tab or a new line", s.id));
                }
                text += &format!("over\t{}\t{other}\n", s.id);
            }
            let Some(o) = &s.offer else { continue };
            let Change { typical, total } = &o.change;
            let fields = [&s.id, &o.function, &o.loss, typical, total, &o.examples, &o.jobs, &o.recording, &o.proof]
                .map(String::as_str);
            if fields.iter().any(|f| !is_field(f)) {
                return Err(format!("{}: a field holds a tab or a new line", s.id));
            }
            text += &format!("loss\t{}\n", fields.join("\t"));
        }
        for s in &self.sentences {
            let state = if s.on { "on" } else { "off" };
            let fields = [&s.id, s.category.title(), state, &s.test, &s.examples, &s.why, &s.text];
            if fields.iter().any(|f| !is_field(f)) {
                return Err(format!("{}: a field holds a tab or a new line", s.id));
            }
            text += &format!("sentence\t{}\n", fields.join("\t"));
        }
        for t in &self.tested {
            let state = if t.won { "won" } else { "not" };
            let about = t.category.map_or("-", Category::title);
            let fields = [&t.id, about, &t.tool, &t.function, state, &t.reason, &t.why];
            if fields.iter().any(|f| !is_field(f)) {
                return Err(format!("{}: a field holds a tab or a new line", t.id));
            }
            text += &format!("tested\t{}\n", fields.join("\t"));
        }
        for note in &self.notes {
            text += &format!("note\t{note}\n");
        }
        Ok(text + &format!("end\t{}\n", self.lines()))
    }

    fn lines(&self) -> usize {
        let more = |s: &Switch| {
            let has = [s.title.is_some(), s.win.is_some(), s.right.is_some(), s.offer.is_some()];
            1 + has.iter().filter(|has| **has).count() + s.over.len()
        };
        self.switches.iter().map(more).sum::<usize>() + self.sentences.len() + self.tested.len() + self.notes.len()
    }

    pub fn switch(&self, id: &str) -> Option<&Switch> {
        self.switches.iter().find(|s| s.id == id)
    }
}

/// Whether a text looks like 2026-12-24.
pub fn is_day(text: &str) -> bool {
    let fits = |(at, b): (usize, u8)| if at == 4 || at == 7 { b == b'-' } else { b.is_ascii_digit() };
    text.len() == 10 && text.bytes().enumerate().all(fits)
}

/// Nothing when one of the two is no number, or when the typical change saves nothing.
fn change(typical: &str, total: &str) -> Option<Change> {
    let number = |text: &str| text.parse::<f64>().ok().filter(|percent| percent.is_finite());
    number(total)?;
    (number(typical)? < 0.0).then(|| Change { typical: typical.into(), total: total.into() })
}
