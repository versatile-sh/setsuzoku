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
/// The tests of reading. The benchmark keeps each one in `sessions/NAME-result`.
pub const READINGS: [&str; 3] = ["short-outputs", "short-outputs-again", "new-forms"];
const NAMED_LOSS: &str = "named_loss";
const CANDIDATE: &str = "candidate";
/// The reason and the wait of a way of our own that is left to a person, whatever the numbers are.
const OF_A_PERSON: [&str; 2] = ["ours-waits", "person"];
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
    /// What a way of our own still waits for: a second recording, or a person.
    #[serde(default)]
    waits: String,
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
    #[serde(default)]
    parts: Vec<Part>,
}

/// One kind of loss with its count.
#[derive(Deserialize)]
struct Part {
    kind: String,
    lost: u64,
    of: u64,
}

impl Loss {
    /// The words of a unit with the counts of this test, or nothing when they do not name every kind of loss.
    fn in_words_of(&self, unit: &str) -> Option<String> {
        let mut words = unit.to_string();
        for part in &self.parts {
            let place = format!("{{{}}}", part.kind);
            if self.parts.len() > 1 && !words.contains(&place) {
                return None;
            }
            words = words.replace(&place, &format!("{} of {}", thousands(part.lost), thousands(part.of)));
        }
        (!words.is_empty() && !words.contains('{')).then_some(words)
    }
}

fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let first = (digits.len() - 1) % 3 + 1;
    let rest = digits.as_bytes()[first..].chunks(3).map(|three| format!(",{}", String::from_utf8_lossy(three)));
    digits[..first].to_string() + &rest.collect::<String>()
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

    /// What a way that lost to another one in a test still did there, when it was cheaper than no way at all.
    fn beside(&self) -> Option<String> {
        let change = self.change_pct.filter(|change| *change < 0.0 && self.reason == "simpler-way")?;
        let right = self.right.as_ref()?;
        Some(format!(
            "There whole jobs with this way cost {:.1}% less than with the text as it was, and {} of {} answers were right \
             against {}. The benchmark keeps it off there only because: {}",
            -change, right.with, right.of, right.without, self.why
        ))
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

    fn is_of_a_person(&self) -> bool {
        self.state == "off" && [self.reason.as_str(), self.waits.as_str()] == OF_A_PERSON
    }

    /// A way that won, that lost something with a name or that is left to a person, and whose description says what is
    /// given up. It asks first.
    fn offer_of(&self, entry: &Entry) -> Option<Offer> {
        if let Some(offer) = self.offer() {
            let loss = self.loss.as_ref()?.in_words_of(&entry.loss)?;
            return Some(Offer { loss, ..offer });
        }
        let cheaper = self.change_pct.is_some_and(|change| change < 0.0);
        let asks = self.state == "on" || self.is_of_a_person() && cheaper;
        let change = self.change_pct.filter(|_| asks && !entry.loss.is_empty())?;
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

    /// Why a person may want a way: the price, the right answers and what is given up, in one line.
    fn in_one_line(&self, offer: &Offer) -> String {
        let right = match &self.right {
            Some(right) if right.with == right.without => "as many right answers".to_string(),
            Some(right) => format!("{} right answers against {}", right.with, right.without),
            None => "quality held".to_string(),
        };
        format!("{:.0}% cheaper, {right}; {}.", offer.change.total().abs(), offer.loss)
    }

    /// What a way wins that is on, or that is proven on its command and waits for whole jobs.
    fn win(&self, command: String, runs: String) -> Option<Win> {
        let change = self.change_pct.filter(|change| self.kinds.is_empty() && *change < 0.0)?;
        Some(Win { command, runs, change: changed(change, self.total_change_pct?) })
    }

    /// The reason of the benchmark behind the change of all jobs added up, which is the number to show for a tool.
    fn why_with_its_total(&self) -> String {
        let change = self.change_pct.zip(self.total_change_pct).map(|(typical, total)| changed(typical, total));
        change.map_or(self.why.clone(), |change| {
            let [total, typical] = change.in_words();
            format!("Whole jobs cost {total}, a typical one {typical}. The proof: {}", self.why)
        })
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

const NOT_IN_RESULTS: [[&str; 5]; 1] = [[
    "memory.ai-memory",
    "ai-memory 3.8.1",
    "remember what an earlier session learned",
    "not-better",
    "It is not proven that it remembers better.",
]];

/// Tools that the benchmark tested and that its file has no row for. A row for the tool takes the place of this one.
fn not_in_results() -> Vec<Tested> {
    let told = |[id, tool, function, reason, why]: [&str; 5]| Tested {
        id: id.into(),
        category: Category::of_work(function),
        tool: tool.into(),
        function: function.into(),
        won: false,
        reason: reason.into(),
        why: why.into(),
    };
    NOT_IN_RESULTS.into_iter().map(told).collect()
}

fn changed(typical: f64, total: f64) -> Change {
    Change { typical: format!("{typical:.1}"), total: format!("{total:.1}") }
}

/// Makes the table for these units from the file, or from the folder with results that holds it.
pub fn make_table(source: &Path, units: &[Unit]) -> Result<Table> {
    let place = if source.is_dir() { source.join("best.json") } else { source.to_path_buf() };
    let bytes = std::fs::read(&place).doing(format!("cannot read {}", place.display()))?;
    follow(&bytes, most(&place)?, &readings(&place)?, units).doing(place.display())
}

/// Notes for each proven way for pasted text which other ways were beside it in its test and are not on there.
/// One of them that is on by a test of its own is told why it stays.
fn compare_pasted(switches: &mut [Switch], units: &[Unit], pasted: &[Choice]) {
    let ways: Vec<(String, &Unit, &Entry)> = units
        .iter()
        .flat_map(|unit| unit.functions.iter().map(move |entry| (unit.id(entry), unit, entry)))
        .filter(|(.., entry)| entry.is_for_paste())
        .collect();
    let kind = |entry: &Entry| entry.output.as_ref().map(|output| output.kind.clone());
    for (id, _, entry) in &ways {
        let Some(winner) = switches.iter().position(|s| s.id == *id && s.on) else { continue };
        let test = switches[winner].test.clone();
        for (other_id, unit, other) in &ways {
            let Some(measured) = other.measured.as_ref().filter(|_| other_id != id && kind(other) == kind(entry))
            else {
                continue;
            };
            let Some(row) = pasted.iter().find(|row| {
                row.test == test && row.side == measured.side && row.tool_hash == unit.source.hash && row.state != "on"
            }) else {
                continue;
            };
            switches[winner].over.push(other_id.clone());
            let stays = switches.iter_mut().find(|s| s.id == *other_id && s.on && s.test != test);
            if let Some((stays, told)) = stays.zip(row.beside()) {
                stays.why =
                    format!("{} It stays on by that test of its own. {id} did better in {test}. {told}", stays.why);
            }
        }
    }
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

/// One command in the test of reading: how many answers were right from each text, and whether that kept the limit.
#[derive(Deserialize)]
struct Asked {
    command: String,
    way: String,
    program_sha256: String,
    projects: u64,
    of: u32,
    right_plain: u32,
    right_short: u32,
    reads_as_well: bool,
}

#[derive(Deserialize)]
struct Reading {
    test: String,
    commands: Vec<Asked>,
}

/// Reads whether Claude answers as well from our short forms. The benchmark keeps it beside its results.
fn readings(best: &Path) -> Result<Vec<Reading>> {
    let Some(root) = best.parent().and_then(Path::parent) else { return Ok(Vec::new()) };
    let mut all = Vec::new();
    for test in READINGS {
        let place = root.join(format!("sessions/{test}-result/result.json"));
        let Ok(bytes) = std::fs::read(&place) else { continue };
        all.push(serde_json::from_slice(&bytes).doing(place.display())?);
    }
    Ok(all)
}

impl Reading {
    /// The number of projects, the reason and its words, when the test asked about this very program.
    fn of(&self, unit: &Unit, entry: &Entry) -> Option<(u64, &'static str, String)> {
        let read = entry.read.as_ref().filter(|read| read.test == self.test)?;
        let id = unit.id(entry);
        let asked: Vec<&Asked> =
            self.commands.iter().filter(|one| one.way == id && one.program_sha256 == unit.source.hash).collect();
        let projects = asked.iter().map(|one| one.projects).min()?;
        let counts: Vec<String> = asked
            .iter()
            .map(|one| {
                let Asked { command, of, right_plain, right_short, .. } = one;
                format!("`{command}` {right_short} of {of}, and {right_plain} from the plain output")
            })
            .collect();
        let counts = format!("Right answers from the short form: {}.", counts.join("; "));
        let (reason, verdict) = match asked.iter().all(|one| one.reads_as_well) {
            true => (
                "read-as-well",
                "Claude reads it as well, so you may switch it on. It is not on by itself, because no saving in whole jobs is proven.",
            ),
            false => ("read-worse", "Claude does not read it as well."),
        };
        let words = [verdict, &counts, &read.weakness].map(str::trim).join(" ");
        Some((projects, reason, words.trim_end().into()))
    }
}

fn follow(bytes: &[u8], whole: Option<String>, readings: &[Reading], units: &[Unit]) -> Result<Table> {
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
            let read = readings.iter().find_map(|reading| Some((reading, reading.of(unit, entry)?)));
            let read = read.filter(|_| measured.is_none());
            let win_of = |choice: &Choice| choice.win(entry.taken(), unit.shown(entry));
            let (on, why) = match (measured, found) {
                (None, _) => match &read {
                    Some((_, (_, name, words))) => {
                        reason = name;
                        (false, words.clone())
                    }
                    None => (false, "no test has measured this call".to_string()),
                },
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
                    reason = match on {
                        true if entry.waits.is_empty() => "proven",
                        true => "own-way",
                        false => "no-saving",
                    };
                    right = choice.right.clone();
                    match (on, entry.waits.is_empty()) {
                        (false, _) => (false, format!("for this kind of question alone no saving is proven: {}", m.kind)),
                        (true, false) => (false, entry.waits.clone()),
                        (true, true) => (true, choice.why_with_its_total()),
                    }
                }
                (_, Some(choice)) if choice.offer_of(entry).is_some() => {
                    (reason, offer, right) = ("named-loss", choice.offer_of(entry), choice.right.clone());
                    let why = match &offer {
                        Some(offer) if choice.state == NAMED_LOSS => {
                            format!("{} {}", choice.in_one_line(offer), choice.why)
                        }
                        _ if choice.is_of_a_person() => {
                            format!("Your choice, because {}. {}", entry.loss, choice.why_with_its_total())
                        }
                        _ => format!("Won with a named loss: {}. {}", entry.loss, choice.why),
                    };
                    (false, why)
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
            let why = match measured {
                Some(m) if (on || offer.is_some()) && !m.weakness.is_empty() => format!("{why} {}", m.weakness),
                _ => why,
            };
            switches.push(Switch {
                id: unit.id(entry),
                category: entry.category,
                title: Some(entry.title.clone()).filter(|title| !title.is_empty()),
                unit_version: unit.version.clone(),
                source: unit.source.hash.clone(),
                on,
                test: measured.map_or(read.as_ref().map_or("-", |(reading, _)| &reading.test), |m| &m.test).into(),
                examples: read
                    .map_or(found.map_or(0, |choice| choice.examples), |(_, (projects, ..))| projects)
                    .to_string(),
                reason: reason.into(),
                why,
                win,
                offer,
                right,
                over: Vec::new(),
            });
        }
    }
    switches.sort_by(|a, b| a.id.cmp(&b.id));
    compare_pasted(&mut switches, units, &best.pasted);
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
    let absent = |choice: &&Choice| {
        let itself = choice.tool == env!("CARGO_PKG_NAME");
        !itself && !choice.tool.is_empty() && !units.iter().any(|unit| unit.unit == choice.tool)
    };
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
    if !invented {
        let unknown =
            |one: &Tested| !best.choices.iter().any(|choice| one.tool.starts_with(&format!("{} ", choice.tool)));
        tested.extend(not_in_results().into_iter().filter(unknown));
    }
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
