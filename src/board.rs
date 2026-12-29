//! What the screen and the page show, read from the store. It holds no rule of its own.

#![cfg_attr(not(screen), allow(dead_code))]

use crate::category::Category;
use crate::short;
use crate::store::{self, State, Status, Store};
use crate::table::{Table, Win};
use crate::text::{NAME, Result};
use crate::unit::{Entry, Unit};
use std::time::SystemTime;

/// The four groups of the list, in the order in which they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    On,
    Asks,
    Waits,
    Off,
}

impl Group {
    /// The words of the short list, so that the screen and the pages say the same.
    pub fn title(self) -> &'static str {
        match self {
            Group::On => short::ON,
            Group::Asks => short::ASKS,
            Group::Waits => short::WAITS,
            Group::Off => short::ALONE,
        }
    }

    pub fn mark(self) -> &'static str {
        match self {
            Group::On => "●",
            Group::Asks => "◐",
            Group::Waits => "○",
            Group::Off => "·",
        }
    }
}

/// How a function is called for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Command,
    Paste,
    Question,
    Session,
    /// Only a start of Claude Code through this program does it.
    Start,
}

/// How much less there is to read or to pay, as the table says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Gain {
    pub total: String,
    pub typical: String,
    /// What is left of the original, in percent.
    pub left: f64,
    /// Whether it is the price of a whole job, and not the size of an output.
    pub jobs: bool,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    /// What people read in place of the id.
    pub title: Option<String>,
    /// One word for the right end of a row that has no number.
    pub brief: Option<&'static str>,
    pub group: Group,
    /// What the person is doing when this way counts.
    pub category: Option<Category>,
    /// A way of our own, and not a tool of somebody else.
    pub ours: bool,
    pub form: Form,
    /// What the person or the agent runs, hands over or asks.
    pub command: String,
    pub tool: String,
    pub version: String,
    /// What tells this way apart: the tool, or the way of the tool when another row has the same command.
    pub way: String,
    /// What runs in its place.
    pub runs: String,
    pub gain: Option<Gain>,
    /// The named loss of a way that a person can say yes to.
    pub loss: Option<String>,
    pub lost: String,
    /// What whole jobs showed about the answers; nothing when no whole job said anything.
    pub answers: Option<&'static str>,
    /// Whole jobs that were right with the way, without it, and how many were run.
    pub right: Option<(u32, u32, u32)>,
    /// The short reason for the state.
    pub short: &'static str,
    pub why: String,
    pub hand: Option<bool>,
    pub accepted: bool,
    /// What the table alone says about a row that a person switched.
    pub table_on: bool,
    /// Why it cannot run on this computer, found by the check of the programs.
    pub problem: Option<String>,
    pub proof: Option<String>,
    /// The whole line with which a person says yes to a named loss.
    pub yes: Option<String>,
    /// The same way in its other form, such as for a pasted text.
    pub twin: Option<(String, Group)>,
    described: Option<String>,
    /// How many tools a start leaves or leaves out.
    few: String,
}

#[derive(Debug, Default)]
pub struct Board {
    pub rows: Vec<Row>,
    /// The version of the table and whether it is invented.
    pub table: Option<(String, bool)>,
    /// The day on which the table in use was written here.
    pub taken: Option<String>,
    /// The day of the newest test in the table.
    pub tested: Option<String>,
    /// Why the table in use cannot be read.
    pub broken: Option<String>,
    pub commands: bool,
    pub off: bool,
    /// Whether the programs were looked at. Until then the board says what the table and the switches say.
    pub checked: bool,
    /// Whether a program changed since the plan was made.
    pub stale: bool,
}

impl Board {
    /// The first picture: from the manifests, the table and the switches. No program is looked at or started.
    pub fn promised(store: &Store) -> Result<Board> {
        let state = store.state()?;
        let (table, broken) = in_use(store, &state);
        let units = store.manifests();
        let status = store::promised(&units, table.as_ref(), &state);
        Ok(Board { broken, ..Board::of(store, &units, status, &state, table) })
    }

    /// The same after a look at every program. It reads and hashes every file of every tool.
    pub fn checked(store: &Store) -> Result<Board> {
        let state = store.state()?;
        let (table, broken) = in_use(store, &state);
        let units = store.units();
        let status = store.status_of(&units, table.as_ref(), &state);
        let stale = store.is_stale_for(table.as_ref(), &status);
        Ok(Board { checked: true, stale, broken, ..Board::of(store, &units, status, &state, table) })
    }

    /// The ways of the tools that came with this program and are not installed, as they would be once they are added.
    pub fn to_add(store: &Store) -> Vec<Row> {
        let Ok(state) = store.state() else { return Vec::new() };
        let (table, _) = in_use(store, &state);
        let table = table.or_else(|| Table::load(crate::shipped::table(store).ok()?.as_ref()).ok());
        let here: Vec<String> =
            store.manifests().iter().filter_map(|(name, _)| name.split('@').next().map(String::from)).collect();
        let mut units: Vec<(String, Result<Unit>)> = crate::shipped::units(store)
            .iter()
            .map(|place| Unit::read(place))
            .filter_map(|unit| unit.ok().map(|unit| (unit.unit.clone(), Ok(unit))))
            .filter(|(name, _)| !here.contains(name))
            .collect();
        units.sort_by(|a, b| a.0.cmp(&b.0));
        let status = store::promised(&units, table.as_ref(), &state);
        Board::of(store, &units, status, &state, table).rows
    }

    fn of(
        store: &Store,
        units: &[(String, Result<Unit>)],
        status: Vec<Status>,
        state: &State,
        table: Option<Table>,
    ) -> Board {
        let found: Vec<&Unit> = units.iter().filter_map(|(_, unit)| unit.as_ref().ok()).collect();
        let mut rows: Vec<Row> = status.into_iter().map(|one| row(one, state, table.as_ref(), &found)).collect();
        for row in rows.iter_mut().filter(|row| row.hand.is_some()) {
            let mut alone = state.clone();
            alone.by_hand.remove(&row.id);
            row.table_on = store::promised(units, table.as_ref(), &alone).iter().any(|s| s.id == row.id && s.on);
        }
        name_the_ways(&mut rows);
        say_what_is_taken(&mut rows);
        let size = |row: &Row| row.gain.as_ref().map_or(100.0, |gain| gain.left);
        rows.sort_by(|a, b| a.group.cmp(&b.group).then(size(a).total_cmp(&size(b))).then_with(|| a.id.cmp(&b.id)));
        let written = state
            .table
            .as_ref()
            .and_then(|name| std::fs::metadata(store.root.join("tables").join(name)).and_then(|m| m.modified()).ok());
        let tested = table.as_ref().and_then(|t| t.recorded.as_deref()).and_then(day_of);
        Board {
            rows,
            table: table.map(|t| (t.version, t.invented)),
            taken: written.map(day),
            tested,
            broken: None,
            commands: state.commands,
            off: store.is_off(),
            checked: false,
            stale: false,
        }
    }

    pub fn count(&self, group: Group) -> usize {
        self.rows.iter().filter(|row| row.group == group).count()
    }

    pub fn ours(&self) -> usize {
        self.rows.iter().filter(|row| row.ours).count()
    }
}

/// The table in use. One that cannot be read leaves the screen open, so that another one can take its place.
fn in_use(store: &Store, state: &State) -> (Option<Table>, Option<String>) {
    match store.table(state) {
        Ok(table) => (table, None),
        Err(why) => (None, Some(why)),
    }
}

const TOGETHER: &str = "on because the whole set was measured together, and no saving is proven for it alone";
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// "2026-12-24" as "24 Dec".
fn day_of(date: &str) -> Option<String> {
    let mut parts = date.split('-').skip(1);
    let month: usize = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    Some(format!("{day} {}", MONTHS.get(month.checked_sub(1)?)?))
}

/// The day and the month, in universal time.
fn day(when: SystemTime) -> String {
    let days = when.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400);
    let shifted = days + 719_468;
    let of_era = shifted % 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let march = (5 * of_year + 2) / 153;
    let number = of_year - (153 * march + 2) / 5 + 1;
    let month = if march < 10 { march + 2 } else { march - 10 };
    format!("{number} {}", MONTHS[month as usize])
}

/// A way that another one took the command from says so.
fn say_what_is_taken(rows: &mut [Row]) {
    let on: Vec<String> = rows.iter().filter(|row| row.group == Group::On).map(|row| row.command.clone()).collect();
    for row in rows.iter_mut().filter(|row| row.group != Group::On && row.hand.is_none()) {
        if row.gain.is_some() && row.loss.is_none() && on.contains(&row.command) {
            row.group = Group::Off;
            row.short = short::TAKEN;
        }
    }
}

/// Names the way where the command alone does not say which one it is, and links the two forms of one way.
fn name_the_ways(rows: &mut [Row]) {
    let shared: Vec<bool> =
        rows.iter().map(|row| rows.iter().any(|other| other.id != row.id && other.command == row.command)).collect();
    let twins: Vec<Option<(String, Group)>> = rows
        .iter()
        .map(|row| {
            let same = |other: &&Row| {
                other.tool == row.tool
                    && row.described.is_some()
                    && other.described == row.described
                    && (other.form == Form::Paste) != (row.form == Form::Paste)
            };
            rows.iter().find(same).map(|other| (other.command.clone(), other.group))
        })
        .collect();
    for ((row, shared), twin) in rows.iter_mut().zip(shared).zip(twins) {
        if shared && let Some(described) = &row.described {
            row.way.clone_from(described);
        }
        row.twin = twin;
    }
    for row in rows.iter_mut().filter(|row| row.form == Form::Start) {
        row.way.clone_from(&row.few);
    }
    let alike: Vec<bool> = rows
        .iter()
        .map(|row| rows.iter().any(|o| o.id != row.id && o.command == row.command && o.way == row.way))
        .collect();
    for (row, alike) in rows.iter_mut().zip(alike) {
        if alike && let Some((_, name)) = row.id.split_once('.') {
            row.way = name.to_string();
        }
    }
}

/// How a way differs, in short words of the description of its tool: "no tags", "Markdown".
fn differs(what: &str) -> Option<String> {
    let what = what.split([';', ':']).next()?;
    let what = what.split(", by ").next()?;
    let after = what.split_once("that you hand over, ").map(|(_, after)| after).or_else(|| {
        let marks = [" without ", " in Markdown", " in the ", " made "];
        marks.iter().find_map(|mark| what.find(mark).map(|at| &what[at + 1..]))
    })?;
    let short = after.strip_prefix("in the ").or_else(|| after.strip_prefix("in ")).unwrap_or(after);
    let short = short.split(" that ").next()?.replace("as small as possible", "small");
    let short = short.replace("without its name", "without file names");
    Some(short.replace("without its ", "no ").replace("without the ", "no ").replace("without ", "no "))
}

fn row(status: Status, state: &State, table: Option<&Table>, units: &[&Unit]) -> Row {
    let found = units
        .iter()
        .find_map(|unit| unit.functions.iter().find(|e| unit.id(e) == status.id).map(|entry| (unit, entry)));
    let switch = table.and_then(|t| t.switch(&status.id));
    let reason = switch.map_or("", |s| s.reason.as_str());
    let hand = state.by_hand.get(&status.id).copied();
    let (said, words) = short::REASONS
        .iter()
        .find(|(name, ..)| *name == reason)
        .map_or((short::ALONE, "`list` says why"), |(_, state, words)| (*state, *words));
    let decided_by_policy = state.commands && status.win.is_some();
    let group = if status.on {
        Group::On
    } else if status.asks() {
        Group::Asks
    } else if said == short::WAITS && !decided_by_policy && status.function.is_some() && hand != Some(false) {
        Group::Waits
    } else {
        Group::Off
    };
    let offer = status.offer.as_ref();
    let change = status.win.as_ref().map(|w| &w.change).or(offer.map(|o| &o.change));
    let gain = change.map(|change| {
        let [total, typical] = change.in_words();
        let jobs = status.win.as_ref().is_none_or(Win::is_of_whole_jobs);
        Gain { total, typical, left: (100.0 + change.total()).clamp(0.0, 200.0), jobs }
    });
    let loss = offer.map(|o| o.loss.clone());
    let yes = offer.map(|o| o.yes(&status.id));
    let lost = match (&loss, &status.win, reason) {
        (Some(loss), ..) => loss.strip_suffix(" are missing").unwrap_or(loss).to_string(),
        (None, Some(_), _) => "nothing".into(),
        (None, None, "no-quality") => "something: the output is smaller and worse".into(),
        _ => "not known".into(),
    };
    let answers = match (loss.is_some(), reason) {
        (true, _) => Some("quality held in whole jobs"),
        (false, "proven") => Some("no proven loss in whole jobs"),
        (false, "read-as-well") => Some("Claude reads it as well"),
        _ => None,
    };
    let test = offer.map(|o| o.proof.as_str()).or(switch.map(|s| s.test.as_str())).filter(|t| *t != "-");
    let (form, command, runs) = match found {
        Some((unit, entry)) => called(&status, unit, entry),
        None => (Form::Command, status.id.clone(), "-".into()),
    };
    let tool = found.map_or_else(|| status.id.clone(), |(unit, _)| unit.unit.clone());
    let problem = status.why.strip_prefix("cannot run: ").map(str::to_string);
    let title = switch
        .and_then(|s| s.title.as_deref())
        .or(found.map(|(_, entry)| entry.title.as_str()))
        .filter(|title| !title.is_empty())
        .map(|title| title.replace('`', ""));
    let brief = gain.is_none().then(|| {
        if status.together {
            "as a set"
        } else {
            match (hand, &problem) {
                (Some(false), _) => "off by you",
                (_, Some(_)) => "cannot run",
                _ if found.is_none() => "cannot run",
                _ => briefly(reason),
            }
        }
    });
    Row {
        title,
        brief,
        version: found.map_or_else(String::new, |(unit, _)| unit.version.clone()),
        described: found.and_then(|(_, entry)| differs(&entry.what)),
        way: tool.clone(),
        few: found.map_or_else(String::new, |(_, entry)| few(entry)),
        proof: test.map(crate::proof_of),
        category: status.category,
        ours: found.is_some_and(|(unit, _)| unit.is_ours()),
        right: switch.and_then(|s| s.right.as_ref()).map(|r| (r.with, r.without, r.of)),
        accepted: state.accepted.contains_key(&status.id),
        table_on: false,
        problem,
        short: match hand {
            None if status.together => TOGETHER,
            Some(true) => "switched on by you",
            Some(false) => "switched off by you",
            None => words,
        },
        why: status.why,
        id: status.id,
        twin: None,
        tool,
        group,
        form,
        command,
        runs,
        gain,
        loss,
        yes,
        lost,
        answers,
        hand,
    }
}

fn few(entry: &Entry) -> String {
    match entry.keeps.len() {
        0 => format!("{} tools fewer", entry.without.len()),
        kept => format!("only {kept} tools"),
    }
}

/// The reason of the benchmark in one or two words.
fn briefly(reason: &str) -> &'static str {
    match reason {
        "no-quality" => "loses something",
        "no-saving" => "no saving",
        "loses-in-whole-jobs" => "costs more",
        "not-held-in-whole-jobs" => "not proven",
        "ours-fewer-right" => "fewer right",
        "read-as-well" => "reads as well",
        "read-worse" => "read worse",
        "simpler-way" => "a simpler way",
        "better-side" => "another way",
        "luck" => "could be luck",
        "fragile" => "one example",
        "mixed" => "mixed test",
        "too-few" => "few examples",
        "no-test" => "not tested",
        "candidate" | "own-way" | "first-part" | "ours-waits" => "not tested yet",
        _ => "",
    }
}

/// The form of a function, what calls for it and what then runs, in the words of the table.
fn called(status: &Status, unit: &Unit, entry: &Entry) -> (Form, String, String) {
    let runs = status.win.as_ref().map_or_else(|| unit.shown(entry), |w| w.runs.clone());
    let runs = runs.split(", by ").next().unwrap_or_default().replace(['{', '}'], "");
    if entry.way == "start" {
        let mut changes = match (entry.keeps.len(), entry.without.len()) {
            (0, 0) => Vec::new(),
            (0, _) => vec![format!("without {}", entry.without.join(", "))],
            _ => vec![format!("with only {}", entry.keeps.join(", "))],
        };
        if !entry.skills_by_name.is_empty() {
            changes.push(format!("{} skills by name only", entry.skills_by_name.len()));
        }
        return (Form::Start, format!("{NAME} claude"), format!("claude {}", changes.join("; ")));
    }
    if entry.way == "question" {
        let asked = format!("ask {}", entry.name.replace('-', " "));
        let command = entry.says.split('`').nth(1).map(str::to_string);
        let runs = command.unwrap_or_else(|| format!("{}, from a map of your code", unit.unit));
        return (Form::Question, asked, runs);
    }
    let taken = entry.taken();
    let command = match taken.strip_prefix("pasted ") {
        Some("json") => "paste JSON".into(),
        Some("html") => "paste web page".into(),
        Some("log") => "paste a log".into(),
        Some("javascript") => "paste JavaScript".into(),
        Some(other) => format!("paste {other}"),
        None if taken.is_empty() => return (Form::Session, "at session start".into(), runs),
        None => taken.replace(" FILE.", " *."),
    };
    (if entry.is_for_paste() { Form::Paste } else { Form::Command }, command, runs)
}
