//! Sets up what we recommend in one go: the ways that one test measured together, and what a person says yes to beside
//! them. The set is a file, the states come from the table, and no way has its name here.

use crate::plan::{Function, Kind};
use crate::store::{READ_AS_WELL, STARTED, State, Status, Store, overlap, refused_unit};
use crate::table::{Change, Offer, Switch, Table};
use crate::text::{NAME, Result, is_field};
use crate::unit::{Entry, Unit};
use crate::{claude, run, sentence, shipped};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

const FIRST_LINE: &str = "start-set\t1";
const NAMED_LOSS: &str = "named-loss";

/// The ways that one test measured together, and what they did there. `tables/start.mjs` writes the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    pub test: String,
    /// The change of the price of all jobs together.
    pub change: Change,
    pub right: [u32; 3],
    pub ways: Vec<String>,
}

impl Set {
    pub fn parse(text: &str) -> Option<Set> {
        let mut lines = text.strip_suffix('\n')?.split('\n');
        if lines.next()? != FIRST_LINE {
            return None;
        }
        let mut one = |name: &str| Some(lines.next()?.strip_prefix(name)?.strip_prefix('\t')?.split('\t'));
        let test = one("test")?.next().filter(|test| !test.is_empty() && is_field(test))?.to_string();
        let mut price = one("price")?.map(String::from);
        let change = Change { total: price.next()?, typical: price.next()? };
        let right: Vec<u32> = one("right")?.map_while(|number| number.parse().ok()).collect();
        let rest: Vec<&str> = lines.collect();
        let (end, ways) = rest.split_last()?;
        let ways: Vec<String> = ways.iter().map(|l| Some(l.strip_prefix("way\t")?.into())).collect::<Option<_>>()?;
        (*end == format!("end\t{}", ways.len()) && !ways.is_empty()).then_some(())?;
        Some(Set { test, change, right: right.try_into().ok()?, ways })
    }

    fn less(&self) -> String {
        self.change.in_words()[0].clone()
    }
}

/// Why a way is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The table turns it on by itself.
    Proven,
    /// Only the whole set was measured with it.
    Together,
    /// It is in the set and leaves something out.
    Asks,
    /// It saves and leaves something out, and it was not in the set.
    More,
}

pub struct Way {
    pub id: String,
    pub unit: String,
    pub title: String,
    pub part: Part,
    /// What whole jobs cost less with it, when that was measured for it alone.
    pub saves: Option<String>,
    pub offer: Option<Offer>,
    /// Whether it is on now.
    on: bool,
    /// Whether the person said yes to its loss before.
    accepted: bool,
    /// Why it stays as it is.
    left: Option<String>,
}

enum Stand {
    Here,
    Add,
    Left(String),
}

struct Tool {
    unit: Unit,
    place: PathBuf,
    stand: Stand,
}

/// Everything that `start` knows before it changes anything.
pub struct Look {
    pub set: Set,
    pub ways: Vec<Way>,
    tools: BTreeMap<String, Tool>,
    state: State,
    table: Table,
    /// Another table than the one in use came with this program.
    other_table: bool,
}

impl Look {
    pub fn new(store: &Store) -> Result<Look> {
        let set = shipped::start_set(store)?;
        let state = store.state()?;
        let came = Table::load(shipped::table(store)?.as_ref());
        let (table, other_table) = match store.table(&state)? {
            Some(table) => {
                let other = came.is_ok_and(|came| came != table);
                (table, other)
            }
            None => (came?, false),
        };
        let units: BTreeMap<String, (PathBuf, Unit)> = shipped::units(store)
            .into_iter()
            .filter_map(|place| Unit::read(&place).ok().map(|unit| (unit.unit.clone(), (place, unit))))
            .collect();
        let here = store.units();
        let status = store.status_of(&here, Some(&table), &state);
        let mut wanted: Vec<(String, bool)> = set.ways.iter().map(|id| (id.clone(), true)).collect();
        wanted.extend(beside(&set, &table, &units).into_iter().map(|id| (id, false)));
        let others: Vec<&Status> =
            status.iter().filter(|s| s.on && !wanted.iter().any(|(id, _)| *id == s.id)).collect();
        let ways: Vec<Way> =
            wanted.iter().map(|(id, in_set)| way(id, *in_set, &table, &state, &units, &status, &others)).collect();
        let refused = store.refused();
        let mut tools = BTreeMap::new();
        for (name, (place, unit)) in units {
            if !ways.iter().any(|way| way.unit == name) {
                continue;
            }
            let have = here.iter().find(|(folder, _)| folder.split('@').next() == Some(&name)).map(|(_, unit)| unit);
            let same = |have: &Unit| have.version == unit.version && have.source.hash == unit.source.hash;
            let by_hand = state.by_hand.iter().any(|(id, on)| *on && id.split('.').next() == Some(&name));
            let stand = match have {
                Some(Ok(have)) if same(have) => Stand::Here,
                Some(Ok(have)) if by_hand => {
                    Stand::Left(format!("you have version {} and switched it on by hand", have.version))
                }
                _ if refused.contains(&refused_unit(&name)) => {
                    Stand::Left(format!("you took it away. `{NAME} unit add {name}` brings it back"))
                }
                _ => match unit.fits().and_then(|()| unit.needed()) {
                    Ok(_) => Stand::Add,
                    Err(why) => Stand::Left(why),
                },
            };
            tools.insert(name, Tool { unit, place, stand });
        }
        Ok(Look { set, ways, tools, state, table, other_table })
    }

    /// The ways of the set that `start` would turn on now, without a yes to a loss.
    pub fn missing(&self) -> Vec<&Way> {
        let free = |way: &&Way| way.part <= Part::Together && !way.on && way.left.is_none();
        self.ways.iter().filter(free).filter(|way| self.can_be_here(way)).collect()
    }

    /// The ways that save and leave something out, which nobody answered yet and whose tool is not here.
    pub fn offers_to_add(&self) -> Vec<&Way> {
        let open = |way: &&Way| self.is_open(way);
        self.ways.iter().filter(open).filter(|way| matches!(self.tools[&way.unit].stand, Stand::Add)).collect()
    }

    fn can_be_here(&self, way: &Way) -> bool {
        self.tools.get(&way.unit).is_some_and(|tool| !matches!(tool.stand, Stand::Left(_)))
    }

    fn is_open(&self, way: &Way) -> bool {
        way.part >= Part::Asks && !way.accepted && way.left.is_none() && self.can_be_here(way)
    }

    fn of(&self, part: Part) -> Vec<&Way> {
        self.ways.iter().filter(|way| way.part == part).collect()
    }

    /// The whole list, before anything changes.
    fn list(&self) -> String {
        let [with, without, of] = self.set.right;
        let count = self.set.ways.len();
        let mut text = format!(
            "What we recommend: {count} ways that our test {} had on together.\n\
             Its {of} whole jobs cost {} with them. {with} were right with them, and {without} without.\n\
             {}\n",
            self.set.test,
            self.set.less(),
            crate::proof_of(&self.set.test)
        );
        let about = [
            (Part::Proven, "Proven, each by itself".to_string()),
            (
                Part::Together,
                "On because the whole set was measured together. Claude reads each as well as the plain output,\n\
                 and no saving is proven for any of them alone"
                    .into(),
            ),
            (Part::Asks, "In the set too, but a small part of the text is left out, so you are asked".into()),
            (Part::More, format!("Saves, asks you first. The {} above does not include any of these", self.set.less())),
        ];
        for (part, title) in about {
            let ways = self.of(part);
            if ways.is_empty() {
                continue;
            }
            let _ = writeln!(text, "\n{title}:");
            let mut last = "";
            for way in ways {
                if last != way.unit {
                    let _ = writeln!(text, "  {}", self.tool_line(&way.unit));
                    last = &way.unit;
                }
                let saves = way.saves.as_ref().map_or(String::new(), |saves| format!(": {saves}"));
                let _ = writeln!(text, "      {}{saves}", way.title);
                if let Some(offer) = &way.offer {
                    let _ = writeln!(text, "      {}", leaves_out(offer));
                }
                if let Some(left) = &way.left {
                    let _ = writeln!(text, "      stays as it is: {left}");
                }
            }
        }
        text
    }

    fn tool_line(&self, name: &str) -> String {
        let Some(tool) = self.tools.get(name) else { return format!("{name}: no description came with this program") };
        let unit = &tool.unit;
        let image = unit.image().map_or(String::new(), |image| format!(", with the Docker image {image}"));
        let origins = unit.origins().join(" and ");
        let from = match (unit.bytes, origins.is_empty()) {
            (_, true) => "no download".to_string(),
            (Some(bytes), _) => format!("{} from {origins}{image}", size(bytes)),
            (None, _) => format!("from {origins}{image}"),
        };
        match &tool.stand {
            Stand::Here => format!("{name} {}, here already", unit.version),
            Stand::Add => format!("{name} {}, {from}", unit.version),
            Stand::Left(why) => format!("{name} {}, left out: {why}", unit.version),
        }
    }
}

/// The ways outside the set that won with a named loss: for each kind of text that the set leaves alone the cheapest one.
fn beside(set: &Set, table: &Table, units: &BTreeMap<String, (PathBuf, Unit)>) -> Vec<String> {
    let kind = |id: &str| entry_of(id, units).map(|(unit, entry)| kind_of(unit, entry));
    let taken: Vec<String> = set.ways.iter().filter_map(|id| kind(id)).collect();
    let mut best: BTreeMap<String, &Switch> = BTreeMap::new();
    let total = |s: &Switch| s.offer.as_ref().map_or(0.0, |offer| offer.change.total());
    for one in table.switches.iter().filter(|s| !s.on && s.reason == NAMED_LOSS && s.offer.is_some()) {
        let Some(kind) = kind(&one.id).filter(|kind| !taken.contains(kind) && !set.ways.contains(&one.id)) else {
            continue;
        };
        let first = best.entry(kind).or_insert(one);
        if total(one) < total(first) {
            *first = one;
        }
    }
    let mut all: Vec<&Switch> = best.into_values().collect();
    all.sort_by(|a, b| total(a).total_cmp(&total(b)));
    all.into_iter().map(|s| s.id.clone()).collect()
}

/// The kind of text that a way is for. Plain text has no kind of its own, so there the command says it.
fn kind_of(unit: &Unit, entry: &Entry) -> String {
    match unit.shape(entry).ok().and_then(|f| f.output) {
        Some((Kind::Text, ..)) | None => entry.taken(),
        Some((kind, ..)) => format!("{kind:?}"),
    }
}

fn entry_of<'a>(id: &str, units: &'a BTreeMap<String, (PathBuf, Unit)>) -> Option<(&'a Unit, &'a Entry)> {
    let (_, unit) = units.get(id.split('.').next()?)?;
    unit.functions.iter().find(|entry| unit.id(entry) == id).map(|entry| (unit, entry))
}

fn way(
    id: &str,
    in_set: bool,
    table: &Table,
    state: &State,
    units: &BTreeMap<String, (PathBuf, Unit)>,
    status: &[Status],
    others: &[&Status],
) -> Way {
    let switch = table.switch(id);
    let found = entry_of(id, units);
    let offer = switch.filter(|s| !s.on && s.reason == NAMED_LOSS).and_then(|s| s.offer.clone());
    let part = match switch {
        Some(_) if offer.is_some() && in_set => Part::Asks,
        Some(_) if offer.is_some() => Part::More,
        Some(s) if s.on => Part::Proven,
        _ => Part::Together,
    };
    let function: Option<Function> = found.and_then(|(unit, entry)| unit.shape(entry).ok());
    let rival = others.iter().find(|s| matches!((&s.function, &function), (Some(a), Some(b)) if overlap(a, b)));
    let left = match (switch, found) {
        _ if state.by_hand.get(id) == Some(&false) => Some("you switched it off".to_string()),
        (None, _) | (_, None) => Some("the table in use or this program does not know it".into()),
        (Some(s), Some((unit, _))) if s.source != unit.source.hash || s.unit_version != unit.version => {
            Some(format!("the table in use is about {} {}", unit.unit, s.unit_version))
        }
        (Some(s), _) if !s.on && offer.is_none() && s.reason != READ_AS_WELL => Some(s.why.clone()),
        _ => rival.filter(|_| part != Part::Proven).map(|s| format!("{} is on for the same thing", s.id)),
    };
    let title = found.map_or(id, |(_, entry)| entry.title.as_str()).replace('`', "");
    Way {
        id: id.into(),
        unit: id.split('.').next().unwrap_or(id).into(),
        title,
        part,
        saves: switch.and_then(saves),
        on: status.iter().any(|s| s.id == id && s.on),
        accepted: offer.as_ref().is_some_and(|offer| state.accepted.get(id) == Some(&offer.loss)),
        offer,
        left,
    }
}

/// What whole jobs cost less with this way alone.
fn saves(switch: &Switch) -> Option<String> {
    let win = switch.win.as_ref().filter(|win| win.is_of_whole_jobs()).map(|win| &win.change);
    match win.or(switch.offer.as_ref().map(|offer| &offer.change)) {
        Some(change) => Some(format!("whole jobs cost {}", change.in_words()[0])),
        None => {
            let told = switch.why.split(',').next()?.strip_prefix("Whole jobs cost ")?;
            Some(format!("whole jobs cost {told}"))
        }
    }
}

/// The loss in one line, as a person reads it before a yes.
pub fn leaves_out(offer: &Offer) -> String {
    match offer.loss.strip_suffix(" are missing") {
        Some(missing) => format!("leaves out {missing}"),
        None => format!("changes: {}", offer.loss),
    }
}

pub fn size(bytes: u64) -> String {
    match bytes {
        0..1_000_000 => format!("{} KB", bytes.div_ceil(1000)),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    }
}

fn print(text: &str) {
    run::write_all(1, text.as_bytes());
}

/// Asks one question. Anything that is neither yes nor no is the answer in capitals.
fn asks(question: &str, normal: bool) -> bool {
    print(&format!("{question} {} ", if normal { "[Y/n]" } else { "[y/N]" }));
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => {
            print("\n");
            false
        }
        Ok(_) => match line.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => true,
            "n" | "no" => false,
            _ => normal,
        },
    }
}

/// Shows the list, takes the yes, changes the state once and then adds the tools one after another.
pub fn start(store: &Store, options: &[&str]) -> Result<String> {
    if options.iter().any(|option| *option != "--yes") {
        return Err("start knows --yes".into());
    }
    let look = Look::new(store)?;
    let person = options.is_empty() && run::is_terminal(0) && run::is_terminal(1);
    let taken_back = store.refused().contains(STARTED);
    print(&look.list());
    if look.other_table {
        print(&format!("\nAnother table came with this program than the one in use. `{NAME} table use` takes it.\n"));
    }
    if taken_back && !person && options.is_empty() {
        return Ok(format!(
            "\nYou took this back before, so nothing was changed. `{NAME} start --yes` does it again.\n"
        ));
    }
    let mut next = look.state.clone();
    let measured = look.ways.iter().filter(|way| way.part == Part::Together && way.left.is_none());
    next.together.extend(measured.map(|way| (way.id.clone(), look.set.test.clone())));
    let waits = |way: &&Way| {
        way.left.is_none()
            && (way.part <= Part::Together || way.accepted)
            && matches!(look.tools.get(&way.unit), Some(Tool { stand: Stand::Add, .. }))
    };
    let mut wanted: Vec<&str> = look.ways.iter().filter(waits).map(|way| way.unit.as_str()).collect();
    let news = next != look.state || look.state.table.is_none() || !wanted.is_empty();
    if person && news {
        let question = if taken_back {
            "\nYou took this back before. Set it up again?".to_string()
        } else {
            "\nSet this up? What leaves something out is asked after this.".into()
        };
        if !asks(&question, !taken_back) {
            return Ok("Nothing was changed.\n".into());
        }
    }
    let open: Vec<&Way> = look.ways.iter().filter(|way| look.is_open(way)).collect();
    if person {
        for ways in questions(&open) {
            if !asks(&question(&ways), false) {
                continue;
            }
            for way in ways {
                next.accepted.extend(way.offer.as_ref().map(|offer| (way.id.clone(), offer.loss.clone())));
                if matches!(look.tools[&way.unit].stand, Stand::Add) {
                    wanted.push(&way.unit);
                }
            }
        }
    }
    let changed = next != look.state || look.state.table.is_none();
    if changed {
        next.table = Some(store.keep_table(&look.table)?);
        store.refuse(STARTED, false)?;
        store.enter(&next, &format!("{STARTED}, the set of {}", look.set.test))?;
    }
    print("\n");
    wanted.sort_by_key(|name| (look.tools[*name].unit.bytes.unwrap_or(u64::MAX), *name));
    wanted.dedup();
    let failed = add(store, &look, &wanted);
    let mut text = end(store, &look, &next, changed || !wanted.is_empty())?;
    let unanswered = open.iter().filter(|way| !next.accepted.contains_key(&way.id)).filter(|_| !person);
    text += &commands(&look, &unanswered.copied().collect::<Vec<_>>());
    if failed.is_empty() {
        return Ok(text);
    }
    print(&text);
    Err(format!("not added: {}. `{NAME} start` tries again and keeps what is here", failed.join(", ")))
}

/// The two ways for web pages share a question, and each kind of text beside the set has one of its own.
fn questions<'a>(open: &[&'a Way]) -> Vec<Vec<&'a Way>> {
    let (set, more): (Vec<&Way>, Vec<&Way>) = open.iter().partition(|way| way.part == Part::Asks);
    let mut all: Vec<Vec<&Way>> = Vec::new();
    for way in set {
        let about = |way: &Way| way.offer.as_ref().map(|offer| offer.function.clone());
        match all.iter_mut().find(|ways| about(ways[0]) == about(way)) {
            Some(ways) => ways.push(way),
            None => all.push(vec![way]),
        }
    }
    all.extend(more.into_iter().map(|way| vec![way]));
    all
}

fn question(ways: &[&Way]) -> String {
    let mut text = String::new();
    for way in ways {
        let saves = way.saves.as_deref().unwrap_or("saves");
        let loss = way.offer.as_ref().map_or(String::new(), leaves_out);
        let _ = write!(text, "\n{}: {saves}; {loss}.", way.title);
    }
    text + if ways.len() == 1 { "\nTurn it on?" } else { "\nTurn them on?" }
}

/// Adds one tool after another and says what happened. A tool that fails does not stop the next one.
fn add<'a>(store: &Store, look: &Look, wanted: &[&'a str]) -> Vec<&'a str> {
    let mut failed = Vec::new();
    for name in wanted {
        let new = !store.manifests().iter().any(|(folder, _)| folder.split('@').next() == Some(*name));
        let done = store.add(&look.tools[*name].place, None);
        match done.and_then(|unit| if new { store.note_brought(name).map(|()| unit) } else { Ok(unit) }) {
            Ok(unit) if unit.source.kind == "none" => {
                print(&format!("{name}: here, it only calls your own programs\n"))
            }
            Ok(_) => print(&format!("{name}: here, and its hash is right\n")),
            Err(why) => {
                print(&format!("{name}: NOT added: {}\n", why.trim_end()));
                failed.push(*name);
            }
        }
    }
    failed
}

/// What is on now, and how a person undoes it or goes on.
fn end(store: &Store, look: &Look, state: &State, news: bool) -> Result<String> {
    let status = store.status(state)?;
    let on = |id: &str| status.iter().any(|s| s.id == id && s.on);
    let count = look.set.ways.iter().filter(|id| on(id)).count();
    let of = look.set.ways.len();
    let mut text = String::new();
    if !news {
        text += "Everything was right already. Nothing was changed.\n";
    }
    let _ = writeln!(text, "{count} of the {of} ways of the test are on.");
    if count < of {
        let _ = writeln!(text, "The {} was measured with all {of} on.", look.set.less());
    }
    let more: Vec<&str> = look.of(Part::More).iter().filter(|way| on(&way.id)).map(|way| way.title.as_str()).collect();
    if !more.is_empty() {
        let _ = writeln!(text, "On beside them, and not in that number: {}.", more.join("; "));
    }
    if status.iter().any(|s| s.on && s.is_for_start()) {
        text += crate::BY_START;
    }
    if store.is_off() {
        let _ = writeln!(text, "But everything is switched off at the moment. `{NAME} on` allows the switches again.");
    }
    if news {
        let _ = writeln!(text, "{}`{NAME} back` takes all of this back, with the tools that it added.", crate::NEXT);
        let hooks = claude::setup(&sentence::hooks(store)).map(|change| change.is_nothing());
        if hooks == Ok(false) && !shipped::is_plugin() {
            let _ = writeln!(
                text,
                "Claude Code does not call {NAME} yet, unless you have its plugin. `{NAME} setup` shows the change of the \
                 settings, and `{NAME} setup --yes` makes it."
            );
        }
    }
    Ok(text)
}

/// The lines with which a person says yes later. A tool that is not here comes first.
fn commands(look: &Look, open: &[&Way]) -> String {
    if open.is_empty() {
        return String::new();
    }
    let mut text =
        "\nThese save, and leave something out. Nobody could be asked here, so they are off. To turn one on:\n"
            .to_string();
    for way in open {
        let Some(offer) = &way.offer else { continue };
        let add = match look.tools[&way.unit].stand {
            Stand::Add => format!("{NAME} unit add {} && ", way.unit),
            _ => String::new(),
        };
        let _ = writeln!(text, "  {add}{}", offer.yes(&way.id));
    }
    text
}
