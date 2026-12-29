//! Sorts everything that was tested into four states, with one short reason each, for the README and for other programs.

use crate::category::Category;
use crate::table::{Right, Switch, Table};
use serde::Serialize;
use std::fmt::Write;

pub const ON: &str = "On";
pub const ASKS: &str = "Asks you first";
pub const WAITS: &str = "Waits for a last proof";
pub const ALONE: &str = "Left alone";
/// Each state, and its words after a number that is not 1.
const STATES: [(&str, &str); 4] =
    [(ON, "on"), (ASKS, "ask you first"), (WAITS, "wait for a last proof"), (ALONE, "left alone")];

pub const TAKEN: &str = "another way is on for the same command";

/// Each reason of the benchmark with its state and its words, in the order of the list.
pub const REASONS: [(&str, &str, &str); 21] = [
    ("proven", ON, "proven"),
    ("named-loss", ASKS, "it leaves something out, and whole jobs were still cheaper and as good"),
    ("candidate", WAITS, "proven on the command, and not in whole jobs"),
    ("own-way", WAITS, "it won in whole jobs, and our way of calling it is not tested yet"),
    ("first-part", WAITS, "its test with whole jobs is not complete"),
    ("ours-waits", WAITS, "our own way, and its second recording is missing"),
    ("read-as-well", WAITS, "Claude reads it as well, and no saving in whole jobs is proven"),
    ("no-quality", ALONE, "it loses something"),
    ("no-saving", ALONE, "no saving is proven"),
    ("not-better", ALONE, "it is not proven to remember better"),
    ("loses-in-whole-jobs", ALONE, "it makes whole jobs worse"),
    ("not-held-in-whole-jobs", ALONE, "whole jobs do not exclude a loss"),
    ("ours-fewer-right", ALONE, "our own way, and fewer whole jobs were right with it"),
    ("read-worse", ALONE, "Claude does not read it as well"),
    ("simpler-way", ALONE, "a simpler way is as good"),
    ("better-side", ALONE, "another way of the same tool is better"),
    ("luck", ALONE, "its win could be luck"),
    ("fragile", ALONE, "its win hangs on one example"),
    ("mixed", ALONE, "only tested together with other things"),
    ("too-few", ALONE, "too few examples"),
    ("no-test", ALONE, "not tested"),
];

#[derive(Serialize)]
pub struct Short {
    /// The results that the list was made from.
    from: String,
    /// The day of the newest recording, as YYYY-MM-DD.
    #[serde(skip_serializing_if = "Option::is_none")]
    recorded: Option<String>,
    states: Vec<State>,
}

#[derive(Serialize)]
struct State {
    state: &'static str,
    entries: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    id: String,
    /// What people read in place of the id.
    name: String,
    category: Option<Category>,
    /// The command, the kind of text or the kind of work.
    #[serde(rename = "for", skip_serializing_if = "Option::is_none")]
    about: Option<String>,
    why: &'static str,
    /// What the test measured, in a few words.
    #[serde(skip_serializing_if = "Option::is_none")]
    measured: Option<String>,
    /// The whole jobs that were right with it and without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    right: Option<Right>,
}

pub fn of(table: &Table) -> Short {
    let taken = |s: &Switch| {
        s.win.as_ref().is_some_and(|win| {
            table.switches.iter().any(|other| other.on && other.win.as_ref().is_some_and(|w| w.command == win.command))
        })
    };
    let mut entries: Vec<(&str, Entry)> = Vec::new();
    for s in &table.switches {
        let (state, why) = if s.on {
            words("proven")
        } else if taken(s) {
            (ALONE, TAKEN)
        } else {
            words(&s.reason)
        };
        let gain = s.win.as_ref().map(|win| win.in_words()).or_else(|| {
            s.offer.as_ref().map(|offer| {
                let [total, typical] = offer.change.in_words();
                format!("Whole jobs cost {total}, a typical one {typical}")
            })
        });
        let about = s.win.as_ref().map(|win| win.command.clone()).or(s.offer.as_ref().map(|o| o.function.clone()));
        entries.push((
            state,
            Entry {
                id: s.id.clone(),
                name: s.title.clone().unwrap_or(s.id.clone()),
                category: Some(s.category),
                about,
                why,
                measured: gain.or_else(|| measured(&s.why)),
                right: s.right.clone(),
            },
        ));
    }
    for s in &table.sentences {
        let (state, why) = words(if s.on { "proven" } else { "no-quality" });
        entries.push((
            state,
            Entry {
                id: s.id.clone(),
                name: format!("the sentence \"{}\"", s.text.trim_end_matches('.')),
                category: Some(s.category),
                about: None,
                why,
                measured: measured(&s.why),
                right: None,
            },
        ));
    }
    let twice = |tool: &str| table.tested.iter().filter(|one| one.tool == tool).count() > 1;
    for t in &table.tested {
        let (_, why) = words(&t.reason);
        let about = Some(t.function.clone());
        entries.push((
            ALONE,
            Entry {
                id: if twice(&t.tool) { t.id.clone() } else { t.tool.clone() },
                name: format!("{} to {}", t.tool, table.work_of(t)),
                category: t.category,
                about,
                why,
                measured: measured(&t.why),
                right: None,
            },
        ));
    }
    entries.sort_by_key(|(_, entry)| (entry.category.is_none(), entry.category));
    let mut states: Vec<State> = STATES.iter().map(|(state, _)| State { state, entries: Vec::new() }).collect();
    for (state, entry) in entries {
        states.iter_mut().find(|one| one.state == state).expect("one of the four").entries.push(entry);
    }
    Short { from: table.from.clone(), recorded: table.recorded.clone(), states }
}

fn words(reason: &str) -> (&'static str, &'static str) {
    let known = REASONS.iter().find(|(name, ..)| *name == reason);
    known.map_or((ALONE, "`list` says why"), |(_, state, why)| (*state, *why))
}

/// What stands after the colon in a reason such as `No saving is proven: whole jobs cost 3% more.`
fn measured(why: &str) -> Option<String> {
    why.strip_prefix(crate::evidence::NO_SAVING).map(|rest| rest.trim_end_matches('.').into())
}

impl Short {
    /// One line with the number of each state, an empty line, and then the whole list.
    pub fn markdown(&self) -> String {
        let count = |(s, (one, many)): (&State, (&str, &str))| match s.entries.len() {
            1 => format!("**1** {}", one.to_lowercase()),
            number => format!("**{number}** {many}"),
        };
        let counts: Vec<String> = self.states.iter().zip(STATES).map(count).collect();
        let mut text = counts.join(" · ") + "\n\n| Today | Why | Which |\n| --- | --- | --- |\n";
        for state in &self.states {
            let mut reasons: Vec<&str> = REASONS.iter().map(|(.., why)| *why).chain([TAKEN]).collect();
            reasons.extend(state.entries.iter().map(|e| e.why).filter(|why| !REASONS.iter().any(|r| r.2 == *why)));
            reasons.dedup();
            let mut name = format!("**{}**", state.state);
            for why in reasons {
                let which: Vec<String> =
                    state.entries.iter().filter(|e| e.why == why).map(|e| e.markdown(state.state == ALONE)).collect();
                if !which.is_empty() {
                    let _ = writeln!(text, "| {} | {why} | {} |", std::mem::take(&mut name), which.join("; "));
                }
            }
        }
        text
    }

    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).expect("only names and words") + "\n"
    }
}

impl Entry {
    fn markdown(&self, with_number: bool) -> String {
        match &self.measured {
            Some(measured) if with_number && self.why != TAKEN => format!("{} ({measured})", self.name),
            _ => self.name.clone(),
        }
    }
}
