//! The folder of this program: installed units, tables, plans, and the choices of the user.
//! Tables, states and plans are named by their hash and never change, so a running session keeps its own.

use crate::category::Category;
use crate::plan::{self, Function, Plan, Way};
use crate::table::{Offer, Table, Win};
use crate::text::{Doing, NAME, Result, hash, is_field, is_hash, write_whole};
use crate::unit::{self, Entry, Unit};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

const FIRST_LINE: &str = "choice-plan\t1";
/// The first word in the log for the one change that `start` makes.
pub const STARTED: &str = "start";
/// The one reason of the table with which a way of a measured set is on: Claude reads it as well, and nothing is lost.
pub const READ_AS_WELL: &str = "read-as-well";

pub struct Store {
    pub root: PathBuf,
}

/// `~/.setsuzoku`, or the folder of an older version when it is there, so that nothing has to move.
fn usual() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let before = data.or_else(|| Some(home.as_ref()?.join(".local/share"))).map(|d| d.join(NAME));
    let new = home.map(|h| h.join(format!(".{NAME}")));
    match (before, new) {
        (Some(before), Some(new)) => Some(if before.is_absolute() && before.is_dir() { before } else { new }),
        (before, new) => new.or(before),
    }
}

/// Which table counts, which switches the user set by hand, and which losses the user accepted, word for word.
/// Without `commands` only what was also tested in whole jobs, without harm, is on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub table: Option<String>,
    pub commands: bool,
    pub by_hand: BTreeMap<String, bool>,
    pub accepted: BTreeMap<String, String>,
    /// The ways that `start` turned on because a test measured the whole set together, each with the name of that test.
    pub together: BTreeMap<String, String>,
}

/// One function of an installed unit, with the reason for its state.
pub struct Status {
    pub id: String,
    /// Nothing for a unit that cannot be read.
    pub category: Option<Category>,
    pub what: String,
    pub on: bool,
    pub why: String,
    /// What it wins on its command, when whole jobs have not proven it.
    pub win: Option<Win>,
    /// On only because the whole set of `start` was measured together.
    pub together: bool,
    /// What the user can accept. It stays here after the yes.
    pub offer: Option<Offer>,
    pub function: Option<Function>,
    /// The ways for pasted text that this one did better than.
    pub over: Vec<String>,
}

impl Status {
    /// Whether the function waits for a yes of the user.
    pub fn asks(&self) -> bool {
        !self.on && self.offer.is_some() && self.function.is_some()
    }

    pub fn is_for_start(&self) -> bool {
        self.function.as_ref().is_some_and(|f| f.way == Way::Start)
    }

    /// Whether the way takes only pages with form fields. Beside it, another way takes all other pages.
    pub fn keeps_fields(&self) -> bool {
        self.function.as_ref().is_some_and(|f| f.form_fields)
    }

    pub fn is_for_paste(&self) -> bool {
        self.function.as_ref().is_some_and(|f| f.way == Way::Paste)
    }

    pub fn word(&self) -> &'static str {
        match (self.on, self.asks()) {
            (true, _) => "on",
            (_, true) => "ask",
            _ => "off",
        }
    }
}

impl Store {
    pub fn open() -> Result<Store> {
        let own = std::env::var_os(format!("{}_HOME", NAME.to_uppercase())).map(PathBuf::from);
        let root = own.or_else(usual).filter(|p| p.is_absolute());
        root.map(|root| Store { root }).ok_or("this program needs a HOME".into())
    }

    /// The plan with this hash. Off, missing, changed and broken all give nothing.
    pub fn plan(&self, name: &str) -> Option<Plan> {
        if !is_hash(name) || self.is_off() {
            return None;
        }
        let bytes = std::fs::read(self.root.join("plans").join(name)).ok()?;
        (hash(&bytes) == name).then(|| plan::parse(&bytes)).flatten()
    }

    pub fn current_plan(&self) -> Option<String> {
        let name = std::fs::read_to_string(self.root.join("plan")).ok()?;
        Some(name.trim_end().to_string()).filter(|n| is_hash(n))
    }

    pub fn is_off(&self) -> bool {
        self.root.join("off").exists()
    }

    pub fn set_off(&self, off: bool) -> Result<()> {
        let mark = self.root.join("off");
        if off {
            write_whole(&mark, b"")
        } else if mark.exists() {
            std::fs::remove_file(&mark).doing("cannot remove the mark")
        } else {
            Ok(())
        }
    }

    /// Keeps the plan that a session started with. A session that is already known keeps its own. When a file changed since
    /// the plan was made, every hash is checked again first, so a moved home folder or an update switches nothing off.
    pub fn pin(&self, session: &str) -> Option<String> {
        let place = self.session(session)?;
        if let Ok(kept) = std::fs::read_to_string(&place) {
            return Some(kept);
        }
        let is_new = |plan: &Plan| plan.functions.iter().all(crate::run::unchanged);
        if !self.current_plan().and_then(|name| self.plan(&name)).is_none_or(|plan| is_new(&plan)) {
            let _ = self.refresh();
        }
        let plan = self.current_plan().unwrap_or_default();
        write_whole(&place, plan.as_bytes()).ok()?;
        self.forget_old_sessions();
        Some(plan)
    }

    /// The plan of a session. One that this program did not see start has none.
    pub fn pinned(&self, session: &str) -> Option<String> {
        std::fs::read_to_string(self.session(session)?).ok()
    }

    fn session(&self, name: &str) -> Option<PathBuf> {
        let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
        let usable = !name.is_empty() && name.len() < 100 && name.bytes().all(plain);
        usable.then(|| self.root.join("sessions").join(name))
    }

    fn forget_old_sessions(&self) {
        for entry in std::fs::read_dir(self.root.join("sessions")).into_iter().flatten().flatten() {
            if is_older_than_a_month(&entry.path()) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    /// The maps of a unit, one folder for each project.
    pub fn maps(&self, unit: &str) -> PathBuf {
        self.root.join("maps").join(unit)
    }

    /// Stands first on the search path of Claude's shell while a tool with a map is on.
    pub fn commands(&self) -> PathBuf {
        self.root.join("commands")
    }

    /// The states so far with the reason for each, the newest last.
    pub fn log(&self) -> Vec<(String, String)> {
        let text = std::fs::read_to_string(self.root.join("log")).unwrap_or_default();
        let entries = text.lines().filter_map(|l| l.split_once('\t'));
        entries.map(|(name, why)| (name.to_string(), why.to_string())).collect()
    }

    pub fn state(&self) -> Result<State> {
        let Some((name, _)) = self.log().pop() else { return Ok(State::default()) };
        let bytes = self.kept("states", &name)?;
        let mut state = State::default();
        for line in String::from_utf8_lossy(&bytes).lines() {
            match line.split('\t').collect::<Vec<_>>().as_slice() {
                ["table", table] => state.table = Some((*table).to_string()),
                ["policy", "commands"] => state.commands = true,
                ["switch", id, on @ ("on" | "off")] => {
                    state.by_hand.insert((*id).to_string(), *on == "on");
                }
                ["accept", id, loss] => {
                    state.accepted.insert((*id).to_string(), (*loss).to_string());
                }
                ["together", id, test] => {
                    state.together.insert((*id).to_string(), (*test).to_string());
                }
                _ => return Err("the kept state is broken".into()),
            }
        }
        Ok(state)
    }

    fn kept(&self, folder: &str, name: &str) -> Result<Vec<u8>> {
        let bytes = std::fs::read(self.root.join(folder).join(name)).doing(format!("{folder}/{name} is missing"))?;
        if hash(&bytes) == name { Ok(bytes) } else { Err(format!("{folder}/{name} was changed")) }
    }

    fn keep(&self, folder: &str, bytes: &[u8]) -> Result<String> {
        let name = hash(bytes);
        write_whole(&self.root.join(folder).join(&name), bytes)?;
        Ok(name)
    }

    pub fn table(&self, state: &State) -> Result<Option<Table>> {
        let Some(name) = &state.table else { return Ok(None) };
        let read = self.kept("tables", name).and_then(|bytes| Table::parse(&String::from_utf8_lossy(&bytes)));
        read.map(Some).map_err(|why| {
            format!(
                "the table in use cannot be read, maybe because another version of {NAME} made it: {why}\n\
                 `{NAME} update` or `{NAME} table use` puts a new one in its place"
            )
        })
    }

    /// The table in use, or nothing when it cannot be read. For the commands that put a new one in its place.
    pub fn table_to_replace(&self, state: &State) -> Option<Table> {
        self.table(state).ok().flatten()
    }

    pub fn keep_table(&self, table: &Table) -> Result<String> {
        self.keep("tables", table.print()?.as_bytes())
    }

    /// Makes a state count from the next session on.
    pub fn enter(&self, state: &State, why: &str) -> Result<()> {
        let mut text = String::new();
        if let Some(table) = &state.table {
            let _ = writeln!(text, "table\t{table}");
        }
        if state.commands {
            text += "policy\tcommands\n";
        }
        for (id, on) in &state.by_hand {
            let _ = writeln!(text, "switch\t{id}\t{}", if *on { "on" } else { "off" });
        }
        for (id, loss) in &state.accepted {
            let _ = writeln!(text, "accept\t{id}\t{loss}");
        }
        for (id, test) in &state.together {
            let _ = writeln!(text, "together\t{id}\t{test}");
        }
        let name = self.keep("states", text.as_bytes())?;
        let mut log = self.log();
        log.push((name, why.replace(['\t', '\n'], " ")));
        self.write_log(&log)?;
        self.refresh()
    }

    fn write_log(&self, log: &[(String, String)]) -> Result<()> {
        let text: String = log.iter().map(|(name, why)| format!("{name}\t{why}\n")).collect();
        write_whole(&self.root.join("log"), text.as_bytes())
    }

    /// Goes back to the state before the last change and says what was undone. The tools that a `start` added go with it.
    pub fn back(&self) -> Result<String> {
        let mut log = self.log();
        let place = log.len();
        let Some((_, undone)) = log.pop() else { return Err("there is nothing to go back to".into()) };
        self.write_log(&log)?;
        if undone.split(',').next() == Some(STARTED) {
            let (gone, kept): (Vec<_>, Vec<_>) = self.brought().into_iter().partition(|(at, _)| *at == place);
            for (_, name) in gone {
                if self.manifests().iter().any(|(folder, _)| folder.split('@').next() == Some(&name)) {
                    self.take_away(&name)?;
                }
            }
            self.write_brought(&kept)?;
        }
        if undone.starts_with(STARTED) || undone.starts_with("table ") && self.state()?.table.is_none() {
            self.refuse(STARTED, true)?;
        }
        self.refresh()?;
        Ok(undone)
    }

    /// The tools that a `start` added, each with the place of that change in the log.
    fn brought(&self) -> Vec<(usize, String)> {
        let text = std::fs::read_to_string(self.root.join("brought")).unwrap_or_default();
        let entries = text.lines().filter_map(|line| line.split_once('\t'));
        entries.filter_map(|(at, name)| Some((at.parse().ok()?, name.to_string()))).collect()
    }

    fn write_brought(&self, all: &[(usize, String)]) -> Result<()> {
        let text: String = all.iter().map(|(at, name)| format!("{at}\t{name}\n")).collect();
        write_whole(&self.root.join("brought"), text.as_bytes())
    }

    /// Remembers that the last `start` in the log added this tool, so that `back` can take it away again.
    pub fn note_brought(&self, name: &str) -> Result<()> {
        let is_start = |(_, why): &(String, String)| why.split(',').next() == Some(STARTED);
        let Some(at) = self.log().iter().rposition(is_start) else { return Ok(()) };
        let mut all = self.brought();
        all.retain(|(_, known)| known != name);
        all.push((at + 1, name.to_string()));
        self.write_brought(&all)
    }

    /// What the person took away again: names of tools, or the whole `start`. A later `start` does not overrule it.
    pub fn refused(&self) -> BTreeSet<String> {
        let text = std::fs::read_to_string(self.root.join("refused")).unwrap_or_default();
        text.lines().map(String::from).collect()
    }

    pub fn refuse(&self, what: &str, refused: bool) -> Result<()> {
        let mut all = self.refused();
        let changed = if refused { all.insert(what.to_string()) } else { all.remove(what) };
        if !changed {
            return Ok(());
        }
        let text: String = all.iter().map(|one| format!("{one}\n")).collect();
        write_whole(&self.root.join("refused"), text.as_bytes())
    }

    /// Every installed unit, or the reason why it cannot be used.
    pub fn units(&self) -> Vec<(String, Result<Unit>)> {
        self.folders(unit::listed)
    }

    /// The manifest of every installed unit, without a look at its files.
    pub fn manifests(&self) -> Vec<(String, Result<Unit>)> {
        self.folders(|folder| Unit::read(&folder.join("unit.toml")))
    }

    fn folders(&self, read: impl Fn(&Path) -> Result<Unit>) -> Vec<(String, Result<Unit>)> {
        let folders = std::fs::read_dir(self.root.join("units")).into_iter().flatten().flatten();
        let mut all: Vec<_> = folders
            .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
            .filter(|(name, _)| !name.starts_with('.'))
            .map(|(name, path)| (name, read(&path)))
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    }

    /// Installs a unit. An older version of the same unit goes away only when the new one is complete.
    pub fn add(&self, manifest: &Path, from: Option<&Path>) -> Result<Unit> {
        let unit = Unit::read(manifest)?;
        unit.fits()?;
        let units = self.root.join("units");
        let draft = units.join(format!(".draft-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&draft);
        let build = || {
            unit.fetch(from, &draft.join("files"))?;
            unit::seal(manifest, &unit, &draft)?;
            for (name, _) in self.units() {
                if name.split('@').next() == Some(&unit.unit) {
                    std::fs::remove_dir_all(units.join(&name)).doing("cannot remove the older version")?;
                }
            }
            std::fs::rename(&draft, units.join(unit.folder())).doing("cannot place the unit")
        };
        build().inspect_err(|_| drop(std::fs::remove_dir_all(&draft)))?;
        self.refuse(&refused_unit(&unit.unit), false)?;
        self.refresh()?;
        Ok(unit)
    }

    /// Takes a tool away because the person said so.
    pub fn remove(&self, name: &str) -> Result<()> {
        self.take_away(name)?;
        self.refuse(&refused_unit(name), true)?;
        self.refresh()
    }

    fn take_away(&self, name: &str) -> Result<()> {
        let found = self.units().into_iter().find(|(folder, _)| folder.split('@').next() == Some(name));
        let (folder, _) = found.ok_or(format!("{name} is not installed"))?;
        std::fs::remove_dir_all(self.root.join("units").join(folder)).doing("cannot remove the unit")?;
        if self.maps(name).exists() {
            std::fs::remove_dir_all(self.maps(name)).doing("cannot remove the maps of the unit")?;
        }
        Ok(())
    }

    /// What is on, what is off, and why, for a state that may not count yet.
    pub fn status(&self, state: &State) -> Result<Vec<Status>> {
        let table = self.table(state)?;
        self.status_with(table.as_ref(), state)
    }

    pub fn status_with(&self, table: Option<&Table>, state: &State) -> Result<Vec<Status>> {
        Ok(self.status_of(&self.units(), table, state))
    }

    /// As `status_with`, for units that were read before.
    pub fn status_of(&self, units: &[(String, Result<Unit>)], table: Option<&Table>, state: &State) -> Vec<Status> {
        decide(units, table, state, |name, unit| {
            let folder = self.root.join("units").join(name).join("files");
            let needed = unit.needed();
            let function = |entry| needed.clone().and_then(|n| unit.function(entry, &folder, &n));
            unit.functions.iter().map(function).collect()
        })
    }

    /// Makes the plan again from the state and the installed units.
    pub fn refresh(&self) -> Result<()> {
        let name = self.keep("plans", &self.fresh_plan()?)?;
        write_whole(&self.root.join("plan"), name.as_bytes())
    }

    /// Whether a program changed since the plan was made. Its functions pass through until the next session starts.
    pub fn is_stale(&self) -> bool {
        self.current_plan().is_some_and(|name| self.fresh_plan().is_ok_and(|text| hash(&text) != name))
    }

    /// As `is_stale`, for a status that was read before.
    pub fn is_stale_for(&self, table: Option<&Table>, status: &[Status]) -> bool {
        let plan = || plan_of(table, status);
        self.current_plan().is_some_and(|name| plan().is_ok_and(|text| hash(&text) != name))
    }

    fn fresh_plan(&self) -> Result<Vec<u8>> {
        let state = self.state()?;
        let table = self.table(&state)?;
        plan_of(table.as_ref(), &self.status_with(table.as_ref(), &state)?)
    }
}

/// How a tool that the person took away stands among what was refused.
pub fn refused_unit(name: &str) -> String {
    format!("unit {name}")
}

/// The plan that holds what is on.
fn plan_of(table: Option<&Table>, status: &[Status]) -> Result<Vec<u8>> {
    let version = table.map_or("none", |t| &t.version);
    let on = status.iter().filter(|s| s.on).filter_map(|s| s.function.as_ref());
    let on: Vec<Function> = on.filter(|f| f.way != Way::Paste).cloned().collect();
    let text = print(version, &on);
    if plan::parse(&text).is_none_or(|p| p.functions != on) {
        return Err("the plan that was made cannot be read back, so the old one stays".into());
    }
    Ok(text)
}

/// What the table and the switches say, before any program is looked at. It tells what a key may still change.
pub fn promised(units: &[(String, Result<Unit>)], table: Option<&Table>, state: &State) -> Vec<Status> {
    decide(units, table, state, |_, unit| unit.functions.iter().map(|entry| unit.shape(entry)).collect())
}

/// The one rule for what is on. `look` gives for each function of a unit what would run, or why it cannot.
fn decide(
    units: &[(String, Result<Unit>)],
    table: Option<&Table>,
    state: &State,
    look: impl Fn(&str, &Unit) -> Vec<Result<Function>>,
) -> Vec<Status> {
    let mut all = Vec::new();
    let mut of_policy = Vec::new();
    let mut of_set = Vec::new();
    for (name, unit) in units {
        let unit = match unit {
            Ok(unit) => unit,
            Err(why) => {
                all.push(Status {
                    id: name.clone(),
                    category: None,
                    what: String::new(),
                    on: false,
                    why: why.clone(),
                    win: None,
                    together: false,
                    offer: None,
                    function: None,
                    over: Vec::new(),
                });
                continue;
            }
        };
        for (entry, function) in unit.functions.iter().zip(look(name, unit)) {
            let id = unit.id(entry);
            let mut choice = choose(unit, entry, table, state);
            if let (true, Err(problem)) = (choice.on, &function) {
                (choice.on, choice.why) = (false, format!("cannot run: {problem}"));
            }
            let Choice { on, by_policy, together, why, win, offer } = choice;
            let over = table.and_then(|t| t.switch(&id)).map_or_else(Vec::new, |s| s.over.clone());
            if on && by_policy {
                of_policy.push((all.len(), unit.source.kind == "none"));
            }
            if on && together {
                of_set.push(all.len());
            }
            all.push(Status {
                id,
                category: Some(entry.category),
                what: entry.what.clone(),
                on,
                why,
                win,
                together: on && together,
                offer,
                function: function.ok(),
                over,
            });
        }
    }
    keep_the_shorter(&mut all, of_policy, &of_set);
    give_way(&mut all, &of_set);
    settle_conflicts(&mut all);
    say_which_goes_first(&mut all);
    all
}

pub fn is_older_than_a_month(path: &Path) -> bool {
    let month = std::time::Duration::from_secs(30 * 24 * 60 * 60);
    let age = std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok());
    age.is_some_and(|age| age > month)
}

struct Choice {
    on: bool,
    by_policy: bool,
    together: bool,
    why: String,
    win: Option<Win>,
    offer: Option<Offer>,
}

fn choose(unit: &Unit, entry: &Entry, table: Option<&Table>, state: &State) -> Choice {
    let id = unit.id(entry);
    let (mut win, mut offer, mut by_policy, mut together) = (None, None, false, false);
    let (on, why) = match table.map(|t| (t, t.switch(&id))) {
        None => (false, "there is no table yet".to_string()),
        Some((table, None)) => (false, format!("table {} does not know it", table.version)),
        Some((_, Some(s))) if s.source != unit.source.hash || s.unit_version != unit.version => {
            (false, format!("the table is about {} {}, and {} is installed", unit.unit, s.unit_version, unit.version))
        }
        Some((_, Some(s))) => {
            offer.clone_from(&s.offer);
            win.clone_from(&s.win);
            by_policy = state.commands && !s.on && s.win.is_some();
            match (&s.offer, state.accepted.get(&id)) {
                (Some(o), Some(said)) if *said == o.loss => (true, format!("you accepted that {said}. {}", s.why)),
                (Some(_), Some(said)) => {
                    (false, format!("you accepted another loss ({said}), so it asks again. {}", s.why))
                }
                _ => match state.together.get(&id).filter(|_| !s.on && !by_policy && s.reason == READ_AS_WELL) {
                    Some(test) => {
                        together = true;
                        (true, together_why(test, &s.why))
                    }
                    None => (s.on || by_policy, s.why.clone()),
                },
            }
        }
    };
    match state.by_hand.get(&id) {
        Some(&wish) if wish != on => {
            let why = format!("switched {} by you; the table says: {why}", if wish { "on" } else { "off" });
            Choice { on: wish, by_policy: false, together: false, why, win, offer }
        }
        _ => Choice { on, by_policy, together, why, win, offer },
    }
}

/// The words of the table hold the invitation to switch it on, which is out of date once the set did.
fn together_why(test: &str, why: &str) -> String {
    let answers = why.split_once("Right answers").map_or(String::new(), |(_, rest)| format!(" Right answers{rest}"));
    format!(
        "`{NAME} start` turned it on with the whole set, which was measured together in {test}. No saving is proven for \
         this way alone. Claude reads it as well as the plain output.{answers}"
    )
}

/// A way of the measured set takes no command from a way that is on for another reason.
fn give_way(all: &mut [Status], of_set: &[usize]) {
    let others: Vec<usize> = (0..all.len()).filter(|i| all[*i].on && !of_set.contains(i)).collect();
    for &place in of_set {
        let same = |other: &&usize| match (&all[place].function, &all[**other].function) {
            (Some(a), Some(b)) => overlap(a, b),
            _ => false,
        };
        if let Some(&other) = others.iter().find(same) {
            all[place].why = format!("{} is on for this command, so it is used. {}", all[other].id, all[place].why);
            (all[place].on, all[place].together) = (false, false);
        }
    }
}

/// Of the ways that only the policy turned on, a command keeps the shortest one, and any other reason to be on goes first.
fn keep_the_shorter(all: &mut [Status], mut of_policy: Vec<(usize, bool)>, of_set: &[usize]) {
    let size = |place: usize| all[place].win.as_ref().map_or(0.0, |win| win.change.typical());
    of_policy.sort_by(|a, b| size(a.0).total_cmp(&size(b.0)).then(b.1.cmp(&a.1)));
    let later = |i: &usize| of_set.contains(i) || of_policy.iter().any(|(place, _)| place == i);
    let first: Vec<usize> = (0..all.len()).filter(|i| all[*i].on && !later(i)).collect();
    let mut kept = first.clone();
    for (place, _) in of_policy {
        let same = |other: &&usize| match (&all[place].function, &all[**other].function) {
            (Some(a), Some(b)) => overlap(a, b),
            _ => false,
        };
        match kept.iter().find(same) {
            None => kept.push(place),
            Some(&other) => {
                let how = if first.contains(&other) { "is on" } else { "is shorter" };
                all[place].why = format!("{} {how} for this command, so it is used. {}", all[other].id, all[place].why);
                all[place].on = false;
            }
        }
    }
}

/// Two functions that could answer the same command disturb each other, so neither of them is used. A way for pasted
/// pages that keeps form fields and one that does not split the pages between them.
fn settle_conflicts(all: &mut [Status]) {
    let on: Vec<usize> = (0..all.len()).filter(|i| all[*i].on).collect();
    for (place, a) in on.iter().enumerate() {
        for b in &on[place + 1..] {
            let (Some(first), Some(second)) = (&all[*a].function, &all[*b].function) else { continue };
            let compared = |x: usize, y: usize| all[x].over.contains(&all[y].id);
            if !overlap(first, second) || compared(*a, *b) || compared(*b, *a) {
                continue;
            }
            let (one, two) = (all[*a].id.clone(), all[*b].id.clone());
            for (place, other) in [(*a, two), (*b, one)] {
                all[place].on = false;
                all[place].why = format!("{other} is on for the same situation too, and two tools never share one");
            }
        }
    }
}

/// Two ways for pasted text that one test compared are both on, and the better one is asked first.
fn say_which_goes_first(all: &mut [Status]) {
    let better: Vec<(String, String)> =
        all.iter().filter(|s| s.on).flat_map(|s| s.over.iter().map(|other| (s.id.clone(), other.clone()))).collect();
    for (first, second) in better {
        let wide = all.iter().find(|s| s.id == first).and_then(|s| s.function.as_ref()?.wide_tables.as_ref());
        let but = wide
            .filter(|wide| wide.by == second)
            .map_or(String::new(), |wide| format!(" and no table gets more than {} columns", wide.most_columns));
        if let Some(status) = all.iter_mut().find(|s| s.id == second && s.on) {
            status.why =
                format!("{first} goes first where both fit{but}, as it did better in the same test. {}", status.why);
        }
    }
}

pub fn overlap(a: &Function, b: &Function) -> bool {
    if a.way == Way::Question || b.way == Way::Question {
        let unit = |f: &Function| f.id.split(|b| *b == b'.').next().map(<[u8]>::to_vec);
        return a.way == b.way && unit(a) != unit(b);
    }
    if [a.way, b.way].iter().any(|way| matches!(way, Way::Line | Way::Session | Way::Start)) {
        return a.way == b.way;
    }
    if a.way == Way::Paste || b.way == Way::Paste {
        return a.way == b.way
            && a.form_fields == b.form_fields
            && a.output.map(|(kind, ..)| kind) == b.output.map(|(kind, ..)| kind);
    }
    let shared = a.command.len().min(b.command.len());
    let ends = |x: &Vec<u8>, y: &Vec<u8>| x.ends_with(y) || y.ends_with(x);
    let same_files =
        a.endings.is_empty() || b.endings.is_empty() || a.endings.iter().any(|x| b.endings.iter().any(|y| ends(x, y)));
    a.command[..shared] == b.command[..shared] && same_files
}

/// Writes a plan in the form that `plan::parse` reads.
pub fn print(table: &str, functions: &[Function]) -> Vec<u8> {
    let mut text = Vec::new();
    let mut line = |name: &str, fields: &[&[u8]]| {
        text.extend(name.bytes());
        for field in fields {
            text.push(b'\t');
            text.extend(*field);
        }
        text.push(b'\n');
    };
    line(FIRST_LINE, &[]);
    line("table", &[if is_field(table) { table.as_bytes() } else { b"unknown" }]);
    for f in functions {
        let way: &[u8] = match f.way {
            Way::Instead => b"instead",
            Way::Filter => b"filter",
            Way::Line => b"line",
            Way::Session => b"session",
            Way::Question => b"question",
            Way::Start => b"start",
            Way::Paste => continue,
        };
        line("function", &[&f.id, way, f.wait_ms.to_string().as_bytes()]);
        for (name, words) in [
            ("command", &f.command),
            ("flags", &f.flags),
            ("endings", &f.endings),
            ("call", &f.call),
            ("without", &f.without),
            ("keeps", &f.keeps),
            ("skills", &f.skills_by_name),
        ] {
            if !words.is_empty() {
                line(name, &words.iter().map(Vec::as_slice).collect::<Vec<_>>());
            }
        }
        if let Some((same, words)) = &f.back {
            let same: &[u8] = match same {
                plan::Same::Bytes => b"bytes",
                plan::Same::Json => b"json",
            };
            line("back", &[&[same], words.iter().map(Vec::as_slice).collect::<Vec<_>>().as_slice()].concat());
        }
        if let Some(path) = &f.text {
            line("text", &[path]);
        }
        if let Some((kind, least, most)) = f.output {
            let kind: &[u8] = match kind {
                plan::Kind::Json => b"json",
                plan::Kind::Html => b"html",
                plan::Kind::Text | plan::Kind::JavaScript | plan::Kind::Log => b"text",
            };
            line("output", &[kind, least.to_string().as_bytes(), most.to_string().as_bytes()]);
        }
        if !f.exits.is_empty() {
            line("exits", &[f.exits.iter().map(u8::to_string).collect::<Vec<_>>().join("\t").as_bytes()]);
        }
        for s in &f.stamps {
            let numbers = [s.size, s.modified, s.changed, s.inode].map(|n| n.to_string()).join("\t");
            line("file", &[&s.path, numbers.as_bytes()]);
        }
        for (key, value) in &f.env {
            line("env", &[key, value]);
        }
    }
    line("end", &[functions.len().to_string().as_bytes()]);
    text
}
