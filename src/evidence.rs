//! Makes a table from `best.json`, the file in which ai-tool-bench says what is best for what, and why.
//! The rule for on and off is there and not here. This program only looks whether the row is about the installed version.

use crate::category::Category;
use crate::table::{Change, Offer, Right, Sentence, Switch, Table, Tested, Win, is_day};
use crate::text::{Doing, Result};
use crate::unit::{Entry, Unit};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

const FORM: &str = "ai-tool-bench-best/1";
const NAMED_LOSS: &str = "named_loss";
const CANDIDATE: &str = "candidate";
/// The beginning of a reason that goes on with what was measured.
pub const NO_SAVING: &str = "No saving is proven: ";

/// It holds names and states, never a command. Fields that are not listed here are for people.
#[derive(Deserialize)]
struct Best {
    schema: String,
    version: String,
    kind: String,
    from: String,
    #[serde(default)]
    recorded: Option<String>,
    choices: Vec<Choice>,
    /// The ways without any tool, in the same form.
    #[serde(default)]
    plain: Vec<Choice>,
    /// Texts for the instructions, in the same form. They belong to no unit.
    #[serde(default)]
    sentences: Vec<Choice>,
    /// The ways to shorten a text that a person hands over, in the same form. The whole job with that text decides.
    #[serde(default)]
    pasted: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    test: String,
    side: String,
    #[serde(default)]
    function: String,
    #[serde(default)]
    plain: String,
    #[serde(default)]
    sentence: String,
    #[serde(default)]
    tool_hash: String,
    #[serde(default)]
    tool_version: String,
    #[serde(default)]
    tool: String,
    examples: u64,
    state: String,
    #[serde(default = "unsaid")]
    reason: String,
    #[serde(default)]
    change_pct: Option<f64>,
    #[serde(default)]
    total_change_pct: Option<f64>,
    #[serde(default)]
    metric: String,
    why: String,
    #[serde(default)]
    kinds: Vec<Kind>,
    #[serde(default)]
    loss: Option<Loss>,
    #[serde(default)]
    saving: Option<Saving>,
    #[serde(default)]
    right: Option<Right>,
}

fn unsaid() -> String {
    "unsaid".into()
}

/// One recording of whole jobs, and the most that all shorter commands together can take off its price.
#[derive(Deserialize)]
struct WholeJobs {
    #[serde(default)]
    usual: bool,
    most_pct: f64,
}

#[derive(Deserialize)]
struct Loss {
    words: String,
}

#[derive(Deserialize)]
struct Saving {
    test: String,
    change_pct: f64,
    total_change_pct: f64,
    examples: u64,
    title: String,
    jobs: String,
}

/// One kind of question inside a test; the tool can be proven for one kind and not for another.
#[derive(Deserialize)]
struct Kind {
    name: String,
    state: String,
}

impl Choice {
    /// A result without a hash can only say no, because nobody can check which file it measured.
    fn speaks_of(&self, unit: &Unit) -> bool {
        let says_no = self.tool_hash.is_empty() && self.state == "off" && self.reason != CANDIDATE;
        self.tool_hash == unit.source.hash || says_no && self.tool_version == unit.version
    }

    /// What a person can say yes to: whole jobs cost less, and the loss has a name.
    fn offer(&self) -> Option<Offer> {
        let (loss, saving) = (self.loss.as_ref()?, self.saving.as_ref()?);
        (self.state == NAMED_LOSS).then(|| Offer {
            function: self.function.clone(),
            loss: loss.words.clone(),
            change: changed(saving.change_pct, saving.total_change_pct),
            examples: saving.examples.to_string(),
            jobs: saving.jobs.clone(),
            recording: saving.title.clone(),
            proof: saving.test.clone(),
        })
    }

    /// A way that won, and whose description names what a person gives up. It asks first all the same.
    fn offer_of(&self, entry: &Entry) -> Option<Offer> {
        let change = self.change_pct.filter(|_| self.state == "on" && !entry.loss.is_empty())?;
        Some(Offer {
            function: entry.title.clone(),
            loss: entry.loss.clone(),
            change: changed(change, self.total_change_pct?),
            examples: self.examples.to_string(),
            jobs: format!("the jobs of the test {}", self.test),
            recording: self.test.clone(),
            proof: self.test.clone(),
        })
    }

    /// What a way wins that is on, or that is proven on its command and waits for whole jobs.
    fn win(&self, command: String, runs: String) -> Option<Win> {
        let change = self.change_pct.filter(|change| self.kinds.is_empty() && *change < 0.0)?;
        Some(Win { command, runs, change: changed(change, self.total_change_pct?) })
    }

    /// The reason of the benchmark. Where no saving is proven, it says what the test measured.
    fn reason(&self) -> String {
        let Some(total) = self.total_change_pct.filter(|_| self.reason == "no-saving") else { return self.why.clone() };
        let percent = total.abs().round();
        let jobs = self.metric.starts_with("cost");
        let words = match (percent == 0.0, total > 0.0) {
            (true, _) if jobs => "whole jobs cost the same".to_string(),
            (true, _) => "the output is as long".to_string(),
            (_, true) if jobs => format!("whole jobs cost {percent}% more"),
            (_, true) => format!("{percent}% more to read"),
            (_, false) if jobs => format!("{percent}% off whole jobs can be luck"),
            (_, false) => format!("{percent}% less to read can be luck"),
        };
        format!("{NO_SAVING}{words}.")
    }

    /// A command does not say which kind of question it answers, so a proof for some kinds only is not enough here.
    fn answer(&self, win: Option<&Win>, whole: Option<&str>) -> (bool, String) {
        if let Some(win) = win {
            let most = whole
                .map_or(String::new(), |most| format!(" All such ways together take at most {most}% off a usual one."));
            let examples = self.examples;
            return (
                false,
                format!(
                    "It wins on this command: {}, in {examples} independent examples, and nothing is lost. \
                     Nobody has proven an effect on a whole job.{most}",
                    win.in_words()
                ),
            );
        }
        let on = self.state == "on" && !self.function.is_empty();
        if !on || self.kinds.iter().all(|kind| kind.state == "on") {
            return (on, self.reason());
        }
        let won: Vec<&str> =
            self.kinds.iter().filter(|kind| kind.state == "on").map(|kind| kind.name.as_str()).collect();
        let won = if won.is_empty() { "the whole test and no kind of question alone".into() } else { won.join(", ") };
        (false, format!("proven only for {won}, and a command does not say what it is about"))
    }
}

fn changed(typical: f64, total: f64) -> Change {
    Change { typical: format!("{typical:.1}"), total: format!("{total:.1}") }
}

/// Makes the table for these units from the file, or from the folder with results that holds it.
pub fn make_table(source: &Path, units: &[Unit]) -> Result<Table> {
    let place = if source.is_dir() { source.join("best.json") } else { source.to_path_buf() };
    let bytes = std::fs::read(&place).doing(format!("cannot read {}", place.display()))?;
    follow(&bytes, most(&place)?, units).doing(place.display())
}

/// Reads how much all shorter commands together can take off a usual job. The benchmark keeps it beside its results.
fn most(best: &Path) -> Result<Option<String>> {
    let Some(place) = best.parent().and_then(Path::parent).map(|root| root.join("docs/whole-jobs.json")) else {
        return Ok(None);
    };
    let Ok(bytes) = std::fs::read(&place) else { return Ok(None) };
    let all: Vec<WholeJobs> = serde_json::from_slice(&bytes).doing(place.display())?;
    Ok(all.iter().find(|one| one.usual).map(|one| format!("{:.1}", one.most_pct)))
}

fn follow(bytes: &[u8], whole: Option<String>, units: &[Unit]) -> Result<Table> {
    let best: Best = serde_json::from_slice(bytes).doing("this file is broken")?;
    if best.schema != FORM {
        return Err(format!("this file has the form {}, and {FORM} is needed", best.schema));
    }
    let invented = match best.kind.as_str() {
        "measured" => false,
        "invented" => true,
        other => return Err(format!("this file is broken: its kind is {other}")),
    };
    if best.recorded.as_ref().is_some_and(|day| !is_day(day)) {
        return Err("this file is broken: the day of the newest recording is no day".into());
    }
    let mut choices = BTreeMap::new();
    for choice in best.choices.iter().chain(&best.plain).chain(&best.sentences).chain(&best.pasted) {
        if !["on", "off", NAMED_LOSS].contains(&choice.state.as_str()) {
            return Err(format!("this file is broken: a state is {}", choice.state));
        }
        if choice.reason == CANDIDATE && (choice.state != "off" || choice.change_pct.is_none_or(|c| c >= 0.0)) {
            return Err(format!("this file is broken: {} in {} wins nothing", choice.side, choice.test));
        }
        if choice.change_pct.is_some() != choice.total_change_pct.is_some() {
            return Err(format!("this file is too old: {} in {} has no total", choice.side, choice.test));
        }
        if choice.state == NAMED_LOSS && choice.offer().is_none() {
            return Err(format!("this file is broken: {} in {} has a loss without a name", choice.side, choice.test));
        }
        if choices.insert((choice.test.as_str(), choice.side.as_str()), choice).is_some() {
            return Err(format!("this file is broken: {} in {} stands there twice", choice.side, choice.test));
        }
    }
    let mut switches = Vec::new();
    for unit in units {
        for entry in &unit.functions {
            let measured = entry.measured.as_ref();
            let found = measured.and_then(|m| choices.get(&(m.test.as_str(), m.side.as_str())).copied());
            let pasted = found.is_some_and(|row| best.pasted.iter().any(|one| std::ptr::eq(one, row)));
            let (mut win, mut offer, mut reason, mut right) = (None, None, "no-test", None);
            let win_of = |choice: &Choice| choice.win(entry.taken(), unit.shown(entry));
            let (on, why) = match (measured, found) {
                (None, _) => (false, "no test has measured this call".to_string()),
                (Some(m), None) => (false, format!("there is no result yet of the test {}", m.test)),
                _ if found.is_some() && pasted != entry.is_for_paste() => {
                    (false, "the test measured the text in another place: pasted by a person is one thing, printed by a command another".to_string())
                }
                (Some(m), Some(choice)) if choice.plain != m.plain => {
                    (false, "the test measured another way".to_string())
                }
                (_, Some(choice)) if choice.plain.is_empty() && !choice.speaks_of(unit) => {
                    (false, format!("the test measured another version than {}", unit.version))
                }
                (Some(m), Some(choice)) if !m.kind.is_empty() => {
                    let on = choice.kinds.iter().any(|kind| kind.name == m.kind && kind.state == "on");
                    reason = if on && !entry.waits.is_empty() { "own-way" } else { "no-saving" };
                    match (on, entry.waits.is_empty()) {
                        (false, _) => (false, format!("for this kind of question alone no saving is proven: {}", m.kind)),
                        (true, false) => (false, entry.waits.clone()),
                        (true, true) => (true, choice.why.clone()),
                    }
                }
                (_, Some(choice)) if choice.offer_of(entry).is_some() => {
                    (reason, offer, right) = ("named-loss", choice.offer_of(entry), choice.right.clone());
                    (false, format!("Won with a named loss: {}. {}", entry.loss, choice.why))
                }
                (_, Some(choice)) => {
                    reason = &choice.reason;
                    (offer, right) = (choice.offer(), choice.right.clone());
                    let waits = choice.reason == CANDIDATE && !entry.is_for_paste();
                    let (on, why) = choice.answer(win_of(choice).filter(|_| waits).as_ref(), whole.as_deref());
                    win = win_of(choice).filter(|_| waits || on);
                    (on, win.as_ref().filter(|_| on).map_or(why.clone(), |win| format!("{}. The proof: {why}", win.in_words())))
                }
            };
            switches.push(Switch {
                id: unit.id(entry),
                category: entry.category,
                title: Some(entry.title.clone()).filter(|title| !title.is_empty()),
                unit_version: unit.version.clone(),
                source: unit.source.hash.clone(),
                on,
                test: measured.map_or("-", |m| m.test.as_str()).into(),
                examples: found.map_or(0, |choice| choice.examples).to_string(),
                reason: reason.into(),
                why,
                win,
                offer,
                right,
            });
        }
    }
    switches.sort_by(|a, b| a.id.cmp(&b.id));
    let sentences = best
        .sentences
        .iter()
        .map(|choice| Sentence {
            id: format!("{}.{}", choice.test, choice.side),
            category: Category::Writes,
            on: choice.state == "on",
            test: choice.test.clone(),
            examples: choice.examples.to_string(),
            why: choice.why.clone(),
            text: choice.sentence.clone(),
        })
        .collect();
    let absent = |choice: &&Choice| !choice.tool.is_empty() && !units.iter().any(|unit| unit.unit == choice.tool);
    let mut tested: Vec<Tested> = best
        .choices
        .iter()
        .filter(absent)
        .map(|choice| Tested {
            id: format!("{}.{}", choice.test, choice.side),
            category: Category::of_work(&choice.function),
            tool: format!("{} {}", choice.tool, choice.tool_version),
            function: choice.function.clone(),
            won: choice.state == "on",
            reason: choice.reason.clone(),
            why: choice.reason(),
        })
        .collect();
    tested.sort_by(|a, b| a.id.cmp(&b.id));
    let table = Table {
        version: best.version,
        invented,
        from: best.from,
        recorded: best.recorded,
        whole,
        switches,
        sentences,
        tested,
        notes: Vec::new(),
    };
    Table::parse(&table.print()?)
}
