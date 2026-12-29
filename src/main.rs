//! Calls the AI tool that is proven for a situation, unchanged, and otherwise changes nothing.
#![cfg_attr(not(test), no_main)]
#![cfg_attr(test, allow(dead_code))]

mod address;
mod begin;
mod board;
mod category;
mod claude;
mod clipboard;
mod columns;
mod evidence;
mod gain;
mod ledger;
mod log;
mod map;
mod overview;
mod page;
mod paste;
mod plan;
mod report;
mod run;
#[cfg(screen)]
mod screen;
mod sentence;
mod shell;
mod shipped;
mod short;
mod skills;
mod start;
mod store;
mod table;
mod text;
mod unit;

use category::Category;
#[cfg(not(test))]
use std::ffi::{CStr, OsStr};
#[cfg(not(test))]
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use store::{State, Status, Store};
use table::{Table, Tested};
use text::{Doing, NAME, Result};

const HELP: &str = " calls the AI tool that a benchmark has proven for a situation. Otherwise it changes nothing.

Set up
  start [--yes]               turns on what we recommend: the set of ways that one test measured together. It shows the whole
                              list first, downloads the tools for it, and asks before anything that leaves something out.
                              `back` takes all of it back. --yes asks nothing and leaves out what would need a question

See
  list                        every function: on or off, and why
  explain -- COMMAND          what would happen with this command, and why
  waiting                     ways that made whole jobs cheaper and leave something out: the saving, the loss, the proof
  sentences                   the proven sentences for your own instructions, and nothing else; you put them there
  tested                      what the benchmark says about tools that are not installed here; nothing calls them
  log                         the changes so far

What was counted
  gain [--json]               a few lines: today and in all, how much shorter, and which way did not help
  gain --line                 one very short line about today, for a status line; nothing when nothing was counted
  page                        writes and opens one page: every tool, what is on, the command that changes it, and what got
                              shorter on this computer
  ledger off|on|clear         stop counting, count again, or forget what was counted; nothing is ever sent anywhere

Start Claude Code
  claude [WORDS]              starts claude with your words as they are. If a function for it is on, some built-in tools are
                              left out. A tool that you name stays, and with --settings, --tools or --agents nothing is left out

Text that you hand over
  paste [FILE]                prints a web page, JSON, JavaScript or a log shorter, if whole jobs with such a pasted text were
                              proven cheaper and as good; else byte for byte as it was. Without FILE it reads the standard input
  paste --clipboard           the same with the text in your clipboard
  ... --as KIND               says what the text is, when its name does not: html, json, log, js, ts or text
  ... --by WAY                takes this way, whatever the page holds: a way such as page.pasted-page, or its tool

Tools
  unit add FILE [--from PATH] install a tool from its description; its download is checked by its hash.
                              A plain name, such as jq, takes the description that came with this program
  unit remove NAME            take a tool away

Choices
  update SOURCE [--look]      make the table again from new results of ai-tool-bench, show what changes, and use it;
                              SOURCE is the folder with the results or the file best.json; --look changes nothing
  table use [FILE]            use this table from the next session on; without FILE the one that came with this program
  table compare FILE          what this table would change
  switch FUNCTION on|off|auto overrule the table for one function
  policy proven|commands      how much proof a way needs before it is on. proven: it was also tested in whole jobs, without
                              harm, and this is the normal state. commands: it is proven shorter on its command and loses nothing
  accept 'FUNCTION: LOSS'     turn on a way that is waiting; you repeat its loss, and `waiting` prints the whole line
  accept --not FUNCTION       take that yes back
  back                        undo the last change
  renew                       look at the installed programs again, after an update of the computer
  off | on                    stop everything at once, or allow it again

Claude Code
  setup [--yes] [--anyway]    show the change of the settings; --yes makes it
  removal [--yes]             show how to take it back; --yes does it

For programs
  run [--plan HASH] -- COMMAND
  hook after|start|prompt|skill|asked|before
  map make MANIFEST PROJECT   makes the map of a project, in the background
  map ask NAME WORDS          a question to the map, from the shell of Claude
  table make SOURCE --units DIR
  table short FILE [--json]   everything that was tested, in four states with one short reason each
  table page FILE             the tables of the README, from a table of choices
  table today FILE            the numbers of docs/DESIGN.md, from a table of choices
  decide PLAN -- COMMAND      the decision alone
  copy                        the copying alone
";

/// Starts without the usual preparation of Rust, which would change how signals reach the wrapped program.
#[allow(clippy::missing_safety_doc)]
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn main(count: i32, words: *const *const libc::c_char) -> i32 {
    let count = usize::try_from(count).unwrap_or(0);
    let words: Vec<&[u8]> = (1..count).map(|i| unsafe { CStr::from_ptr(*words.add(i)) }.to_bytes()).collect();
    match words.as_slice() {
        [b"run", b"--plan", name, b"--", command @ ..] if !command.is_empty() => {
            let name = std::str::from_utf8(name).unwrap_or_default();
            let plan = Store::open().ok().and_then(|s| s.plan(name));
            run::command(plan.as_ref(), command)
        }
        [b"run", b"--", command @ ..] if !command.is_empty() => {
            let plan = Store::open().ok().and_then(|s| s.plan(&s.current_plan()?));
            run::command(plan.as_ref(), command)
        }
        [b"hook", which] => claude::hook(std::str::from_utf8(which).unwrap_or_default()),
        [b"hook", which, b"--plugin"] => claude::hook_of_plugin(std::str::from_utf8(which).unwrap_or_default()),
        [b"decide", place, b"--", command @ ..] => {
            let plan = std::fs::read(OsStr::from_bytes(place)).ok().and_then(|b| plan::parse(&b));
            let chosen = plan.as_ref().and_then(|p| Some(p.functions[plan::decide(p, command)?].id.as_slice()));
            run::write_all(1, &[chosen.unwrap_or(b"pass through"), b"\n"].concat());
        }
        [b"map", b"ask", name, words @ ..] => match Store::open() {
            Ok(store) => map::command(&store, name, words),
            Err(_) => return 1,
        },
        [b"copy"] => copy(),
        [b"claude", words @ ..] => {
            let Err(why) = start::claude(words);
            run::write_all(2, format!("{NAME}: {why}\n").as_bytes());
            return 1;
        }
        #[cfg(screen)]
        [] if run::is_terminal(0) && run::is_terminal(1) => return screen::open(),
        #[cfg(screen)]
        [b"open"] => return screen::open(),
        [b"paste", options @ ..] => {
            let options: Option<Vec<&str>> = options.iter().map(|w| std::str::from_utf8(w).ok()).collect();
            return i32::from(paste::person(&options.unwrap_or(vec!["--"])));
        }
        _ => {
            let words: Option<Vec<&str>> = words.iter().map(|w| std::str::from_utf8(w).ok()).collect();
            let done = words.ok_or("the arguments are not plain text".to_string()).and_then(|w| person(&w));
            match done {
                Ok(text) => run::write_all(1, text.as_bytes()),
                Err(why) => {
                    run::write_all(2, format!("{NAME}: {why}\n").as_bytes());
                    return 1;
                }
            }
        }
    }
    0
}

fn copy() {
    let mut buffer = [0; 1 << 16];
    loop {
        let got = unsafe { libc::read(0, buffer.as_mut_ptr().cast(), buffer.len()) };
        if got <= 0 {
            return;
        }
        run::write_all(1, &buffer[..got as usize]);
    }
}

fn person(words: &[&str]) -> Result<String> {
    let store = Store::open()?;
    match words {
        ["start", options @ ..] => begin::start(&store, options),
        _ => said(&store, words),
    }
}

/// One command of a person. The screen calls it too, so that it can do nothing that a command cannot.
fn said(store: &Store, words: &[&str]) -> Result<String> {
    match words {
        [] | ["help" | "--help" | "-h"] => Ok(format!("{NAME}{HELP}")),
        ["--version"] => Ok(format!("{NAME} {}\n", env!("CARGO_PKG_VERSION"))),
        ["list"] => list(store),
        ["explain", "--", command @ ..] if !command.is_empty() => explain(store, command),
        ["sentences"] => sentences(store),
        ["tested"] => tested(store),
        ["waiting"] => waiting(store),
        ["accept", "--not", id] => refuse(store, id),
        ["accept", line] => accept(store, line),
        ["log"] => Ok(store.log().iter().map(|(name, why)| format!("{}  {why}\n", &name[..12])).collect()),
        ["page"] => show_page(store),
        ["gain"] => Ok(gain::lines(store)),
        ["gain", "--json"] => Ok(gain::json(store)),
        ["gain", "--line"] => Ok(gain::line(store)),
        ["ledger", "clear"] => ledger::clear(store).map(|()| "The ledger is empty.\n".into()),
        ["ledger", wish @ ("on" | "off")] => ledger::switch(store, *wish == "on").map(|()| match *wish {
            "on" => "Calls are counted again, on this computer only.\n".into(),
            _ => "The ledger is off. Nothing new is counted.\n".into(),
        }),
        ["unit", "add", manifest] => add(store, manifest, None),
        ["unit", "add", manifest, "--from", place] => add(store, manifest, Some(Path::new(place))),
        ["unit", "remove", name] => store.remove(name).map(|()| format!("{name} is gone.\n")),
        ["table", "use"] => use_table(store, &shipped::table(store)?, false),
        ["table", "use", place] => use_table(store, place, false),
        ["table", "use", place, "--invented"] => use_table(store, place, true),
        ["table", "compare", place] => {
            let state = store.state()?;
            difference(store, &state, &Table::load(Path::new(place))?)
        }
        ["update", place] => update(store, place, false, false),
        ["update", place, "--look"] => update(store, place, true, false),
        ["update", place, "--invented"] => update(store, place, false, true),
        ["table", "make", source, "--units", units] => make_table(source, units),
        ["switch", id, wish @ ("on" | "off" | "auto")] => switch(store, id, wish),
        ["renew"] => store.refresh().map(|()| format!("The installed programs were checked again.\n{NEXT}")),
        ["back"] => Ok(format!("Undone: {}.\n{NEXT}", store.back()?)),
        ["off"] => store.set_off(true).map(|()| "Everything is off, also in sessions that run now.\n".into()),
        ["on"] => store.set_off(false).map(|()| "The switches count again.\n".into()),
        ["map", "make", manifest, project] => map::make(store, manifest, project).map(|()| String::new()),
        ["table", "short", place] => Ok(short::of(&Table::load(Path::new(place))?).markdown()),
        ["table", "short", place, "--json"] => Ok(short::of(&Table::load(Path::new(place))?).json()),
        ["table", "page", place] => Ok(page::print(&Table::load(Path::new(place))?)),
        ["table", "today", place] => Ok(page::today(&Table::load(Path::new(place))?)),
        ["policy", name @ ("commands" | "proven")] => policy(store, name),
        ["setup", options @ ..] => setup(store, options),
        ["removal", options @ ..] => removal(store, options),
        _ => Err(format!("this is not known: {}\nTry: {NAME} help", words.join(" "))),
    }
}

/// Writes the page, and opens it where there is a screen to open it on.
fn show_page(store: &Store) -> Result<String> {
    let place = report::write(store)?;
    let seen = ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|name| std::env::var_os(name).is_some());
    let opener = seen.then(|| run::find(b"xdg-open")).flatten();
    let opened = opener.is_some_and(|program| {
        use std::process::{Command, Stdio};
        let mut command = Command::new(<std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(program));
        command.arg(&place).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        command.spawn().is_ok()
    });
    let done = if opened { "Opened" } else { "Nothing here can open it. The page is" };
    Ok(format!("{done}: {}\n", place.display()))
}

/// Handed over text has no session, so a choice about it counts at once.
const AT_ONCE: &str = "It counts from the next `paste` on.\n";
const BY_START: &str =
    concat!("It works only when you start Claude Code with `", env!("CARGO_PKG_NAME"), " claude`.\n");
const NEXT: &str = "It counts from the next session on. A session that runs now keeps its choices.\n";

fn heading(store: &Store, state: &State) -> Result<String> {
    let mut text = match store.table(state)? {
        None => "No table is in use, so every command passes through unchanged.\n".to_string(),
        Some(t) => format!(
            "Table {}{}, from {}{}\n",
            t.version,
            if t.invented { " (INVENTED, for a demonstration)" } else { "" },
            t.from,
            t.recorded.as_ref().map_or(String::new(), |day| format!(", with recordings until {day}"))
        ),
    };
    text += if state.commands {
        "Policy commands: a way is on that is proven shorter on its command and loses nothing, by your wish.\n"
    } else {
        "Policy proven: only a way that was also tested in whole jobs, without harm, is on.\n"
    };
    if let Some(test) = state.together.values().next() {
        text += &format!(
            "Set of `{NAME} start`: beside that, ways are on that {test} measured together. No saving is proven for one of them alone.\n"
        );
    }
    if store.is_off() {
        text += &format!("Everything is switched off at the moment. `{NAME} on` allows the switches again.\n");
    }
    if store.is_stale() {
        text += &format!(
            "A program changed since the last look. The next session looks again, and `{NAME} renew` does it now.\n"
        );
    }
    Ok(text)
}

fn list(store: &Store) -> Result<String> {
    let state = store.state()?;
    let all = store.status(&state)?;
    let on = all.iter().filter(|s| s.on).count();
    let look = begin::Look::new(store).ok();
    let missing = look.as_ref().map_or(0, |look| look.missing().len());
    let mut text = match (all.is_empty(), missing) {
        (true, _) => format!(
            "{NAME} start\n  This one command sets up everything that we recommend. It shows the list first.\n\n"
        ),
        (false, 0) => String::new(),
        (false, n) => format!("{NAME} start\n  This turns on {n} more that we recommend. It shows the list first.\n\n"),
    };
    text += &heading(store, &state)?;
    text += &match (all.len(), on) {
        (0, _) => "No tool is installed.\n".to_string(),
        (n, 0) => format!("0 of {n} functions are on. Every command passes through unchanged.\n"),
        (n, on) => format!("{on} of {n} functions are on. Everything else passes through unchanged.\n"),
    };
    let wins = all.iter().filter(|s| !s.on && s.win.is_some() && s.function.is_some()).count();
    if wins > 0 && !state.commands {
        text += &format!(
            "{wins} of the others win on their command and wait for that proof. `{NAME} policy commands` turns them on now.\n"
        );
    }
    let offers = look.as_ref().map(|look| look.offers_to_add()).unwrap_or_default();
    text += &rows(&all, store.table(&state)?.as_ref(), &offers);
    for problem in map::problems(store) {
        text += &format!("\n{problem}\n");
    }
    Ok(text)
}

/// Everything that can be on: what is on, what asks first and what is off, and each part by what the person is doing.
fn rows(all: &[Status], table: Option<&Table>, offers: &[&begin::Way]) -> String {
    const STATES: [(&str, &str); 4] = [
        ("on", "on"),
        ("set", "on because the whole set was measured together"),
        ("ask", "Saves, asks you first"),
        ("off", "off"),
    ];
    const ASKS: usize = 2;
    let rank = |word: &str| STATES.iter().position(|(name, _)| *name == word).unwrap_or(STATES.len() - 1);
    let right = |id: &str| table?.switch(id)?.right.as_ref().map(|right| format!("    {}\n", right.in_words()));
    let functions = all.iter().map(|s| {
        let more = right(&s.id).unwrap_or_default();
        (
            rank(if s.together { "set" } else { s.word() }),
            s.category,
            format!("\n{:<4}{}  {}\n    {}\n{more}", s.word(), s.id, s.what, s.why),
        )
    });
    let sentences = table.iter().flat_map(|t| &t.sentences).map(|s| {
        let state = if s.on { "on" } else { "off" };
        let about = format!("\n{state:<4}{}  a sentence for your instructions: {}\n    {}\n", s.id, s.text, s.why);
        (rank(state), Some(s.category), about)
    });
    let offers = offers.iter().filter_map(|way| {
        let (offer, saves) = (way.offer.as_ref()?, way.saves.as_deref()?);
        let add = format!("Its tool is not here yet: {NAME} unit add {}", way.unit);
        let about = format!("\nask {}  {}\n    {saves}; {}\n    {add}\n", way.id, way.title, begin::leaves_out(offer));
        Some((ASKS, None, about))
    });
    let mut rows: Vec<(usize, Option<Category>, String)> = functions.chain(sentences).chain(offers).collect();
    rows.sort_by_key(|(state, category, _)| (*state, *category));
    let (mut text, mut last) = (String::new(), None);
    for (state, category, row) in rows {
        let title = match (state, category) {
            (ASKS, _) => STATES[ASKS].1.to_string(),
            (_, category) => format!("{}, {}", category.map_or("Cannot be used", Category::title), STATES[state].1),
        };
        if last.as_ref() != Some(&title) {
            text += &format!("\n{title}\n");
            last = Some(title);
        }
        text += &row;
    }
    text
}

fn sentences(store: &Store) -> Result<String> {
    let table = store.table(&store.state()?)?.filter(|_| !store.is_off());
    let on = table.iter().flat_map(|t| &t.sentences).filter(|s| s.on);
    Ok(on.map(|s| format!("{}\n", s.text)).collect())
}

fn tested(store: &Store) -> Result<String> {
    let table = store.table(&store.state()?)?.ok_or("no table is in use")?;
    if table.tested.is_empty() {
        return Ok("The table names no tool that is not installed here.\n".into());
    }
    let told = |t: &Tested| format!("{} for: {}\n    {}\n    {}\n", t.tool, table.work_of(t), t.verdict(), t.why);
    let all: Vec<String> = table.tested.iter().map(told).collect();
    Ok(format!("Not installed here, so nothing calls them:\n\n{}", all.join("\n")))
}

fn explain(store: &Store, command: &[&str]) -> Result<String> {
    let state = store.state()?;
    let mut text = heading(store, &state)?;
    let words: Vec<&[u8]> = command.iter().map(|w| w.as_bytes()).collect();
    let mut answer = None;
    for s in store.status(&state)? {
        let Some(function) = s.function.as_ref().filter(|f| plan::matches(f, &words)) else { continue };
        text += &format!("{:<4}{}  {}\n    {}\n", s.word(), s.id, s.what, s.why);
        if s.on && !store.is_off() {
            let call = plan::fill(function, &words);
            let call: Vec<_> = call.iter().map(|w| shell::quoted(&String::from_utf8_lossy(w))).collect();
            let when = match function.output {
                None => "Runs instead".to_string(),
                Some((kind, least, most)) => {
                    format!(
                        "Reads the output, if it is {} of {least} to {most} bytes",
                        format!("{kind:?}").to_lowercase()
                    )
                }
            };
            answer = Some(format!(
                "{when}: {}\nIf that fails, the command counts as if nothing were installed.\n",
                call.join(" ")
            ));
        }
    }
    if answer.is_none() && !text.contains("\n    ") {
        text += "No installed function was made for this command.\n";
    }
    Ok(text + &answer.unwrap_or("Passes through unchanged.\n".into()))
}

fn add(store: &Store, manifest: &str, from: Option<&Path>) -> Result<String> {
    let unit = store.add(&shipped::description(store, manifest)?, from)?;
    let names: Vec<_> = unit.functions.iter().map(|e| unit.id(e)).collect();
    let from = if unit.source.kind == "none" { "it only calls your own programs" } else { "its hash is right" };
    Ok(format!(
        "{} {} is installed, and {from}. Licence {}, {}\nFunctions: {}\n",
        unit.unit,
        unit.version,
        unit.licence,
        unit.home,
        names.join(", ")
    ))
}

fn difference(store: &Store, state: &State, table: &Table) -> Result<String> {
    let used = store.table_to_replace(state);
    let old = store.status_with(used.as_ref(), state)?;
    let new = store.status_with(Some(table), state)?;
    let mut text = changes(&old, &new);
    let was =
        |id: &str, words: &str| used.iter().flat_map(|t| &t.sentences).any(|s| s.on && s.id == id && s.text == words);
    for s in table.sentences.iter().filter(|s| s.on && !was(&s.id, &s.text)) {
        text += &format!("on  {}  a sentence for your instructions: {}\n    now:    {}\n", s.id, s.text, s.why);
    }
    for s in used.iter().flat_map(|t| &t.sentences).filter(|s| s.on) {
        if !table.sentences.iter().any(|new| new.on && new.id == s.id && new.text == s.text) {
            text += &format!("off {}  take this out of your instructions: {}\n", s.id, s.text);
        }
    }
    let before = |id: &str| used.iter().flat_map(|t| &t.tested).find(|t| t.id == id);
    for t in &table.tested {
        if before(&t.id).is_some_and(|old| (old.won, &old.reason) != (t.won, &t.reason)) {
            text += &format!(
                "new result for {}, which is not installed here: {}\n    now:    {}\n",
                t.tool,
                t.verdict(),
                t.why
            );
        }
    }
    if text.is_empty() {
        text = "No switch changes.\n".into();
    }
    Ok(text)
}

fn use_table(store: &Store, place: &str, invented: bool) -> Result<String> {
    install(store, &Table::load(Path::new(place))?, invented)
}

/// Makes the table from new results and uses it. A running session keeps the plan that it started with.
fn update(store: &Store, place: &str, look: bool, invented: bool) -> Result<String> {
    let units: Vec<_> = store.units().into_iter().filter_map(|(_, unit)| unit.ok()).collect();
    let table = evidence::make_table(Path::new(place), &units)?;
    if units.is_empty() && table.sentences.is_empty() {
        return Err("no tool is installed, so there is nothing to choose".into());
    }
    let state = store.state()?;
    if store.table_to_replace(&state).as_ref() == Some(&table) {
        return Ok(format!("Table {} is in use already. Nothing changed.\n", table.version));
    }
    if look {
        return preview(store, &table);
    }
    install(store, &table, invented)
}

/// What a table would change, without changing it.
fn preview(store: &Store, table: &Table) -> Result<String> {
    let text = difference(store, &store.state()?, table)?;
    Ok(format!("Table {}, not in use:\n{text}Nothing was written.\n", table.version))
}

fn install(store: &Store, table: &Table, invented: bool) -> Result<String> {
    if table.invented && !invented {
        return Err("this table is invented and proves nothing. For a demonstration, add --invented".into());
    }
    let mut state = store.state()?;
    let text = difference(store, &state, table)?;
    state.table = Some(store.keep_table(table)?);
    store.refuse(store::STARTED, false)?;
    store.enter(&state, &format!("table {}", table.version))?;
    Ok(format!("Table {} is in use.\n{text}{NEXT}", table.version))
}

fn switch(store: &Store, id: &str, wish: &str) -> Result<String> {
    let mut state = store.state()?;
    let all = store.status(&state)?;
    let found = all.iter().find(|s| s.id == id).ok_or_else(|| unknown(id))?;
    if let (true, "on", Some(offer)) = (found.asks(), wish, &found.offer) {
        return Err(format!("{id} leaves something out, so it needs your yes in words:\n  {}", offer.yes(id)));
    }
    match wish {
        "auto" => state.by_hand.remove(id),
        other => state.by_hand.insert(id.into(), other == "on"),
    };
    let others = if wish == "on" { one_start(&all, &mut state, id) } else { String::new() };
    store.enter(&state, &format!("switch {id} {wish}"))?;
    Ok(stands(store, &state, id)? + &others)
}

/// Says how much proof a way needs before it is on. Losses that a person accepted and switches by hand stay.
fn policy(store: &Store, name: &str) -> Result<String> {
    let old = store.state()?;
    let new = State { commands: name == "commands", ..old.clone() };
    if new == old {
        return Ok(format!("The policy is {name} already. Nothing changed.\n"));
    }
    let text = changes(&store.status(&old)?, &store.status(&new)?);
    store.enter(&new, &format!("policy {name}"))?;
    Ok(format!(
        "The policy is {name} now.\n{}{NEXT}",
        if text.is_empty() { "No switch changes.\n".into() } else { text }
    ))
}

fn changes(old: &[Status], new: &[Status]) -> String {
    let differ = old.iter().zip(new).filter(|(a, b)| a.word() != b.word());
    differ.map(|(a, b)| format!("{:<4}{}\n    before: {}\n    now:    {}\n", b.word(), b.id, a.why, b.why)).collect()
}

fn unknown(id: &str) -> String {
    format!("{id} is not a function of an installed tool. See: {NAME} list")
}

fn stands(store: &Store, state: &State, id: &str) -> Result<String> {
    let now = store.status(state)?.into_iter().find(|s| s.id == id);
    Ok(now.map_or(NEXT.into(), |s| {
        let word = if s.asks() { "waiting for your yes" } else { s.word() };
        let why = match &s.offer {
            Some(offer) if s.on && state.accepted.contains_key(id) => format!("you accepted that {}.", offer.loss),
            _ => s.why.clone(),
        };
        let hooks = match s.on {
            true if s.is_for_start() => BY_START,
            _ => "",
        };
        format!("{} is {word}: {why}\n{}{hooks}", s.id, if s.is_for_paste() { AT_ONCE } else { NEXT })
    }))
}

/// Lists every way that waits, the cheaper one of a function first. It recommends none.
fn waiting(store: &Store) -> Result<String> {
    let state = store.state()?;
    let mut text = heading(store, &state)?;
    let mut all: Vec<_> = store.status(&state)?.into_iter().filter(Status::asks).collect();
    let key = |s: &Status| s.offer.as_ref().map(|o| (o.function.clone(), o.change.total()));
    all.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal));
    if all.is_empty() {
        return Ok(text + "Nothing waits for your yes.\n");
    }
    text += "These ways made whole jobs cheaper, and each leaves something out or changes it. None runs before you say yes.\n";
    let mut before = None;
    for (s, o) in all.iter().filter_map(|s| Some((s, s.offer.as_ref()?))) {
        let [total, typical] = o.change.in_words();
        if before != Some(&o.function) {
            text += &format!("\n{}\n", o.function);
        }
        before = Some(&o.function);
        text += &format!("\n  {}  {}\n", s.id, s.what);
        for (name, says) in [
            (if left_out(&o.loss) == o.loss { "changes" } else { "leaves out" }, left_out(&o.loss)),
            (
                "price",
                format!("whole jobs cost {total}, a typical one {typical}, in {} independent examples", o.examples),
            ),
            ("only for", o.jobs.clone()),
            ("recorded", o.recording.clone()),
            ("proof", proof_of(&o.proof)),
            ("your yes", o.yes(&s.id)),
        ] {
            text += &format!("    {name:<12}{says}\n");
        }
    }
    let split = match all.iter().any(Status::keeps_fields) {
        true => " A way for pasted pages with form fields and one for the other pages can both be on.",
        false => "",
    };
    Ok(text
        + "\nNobody measured the price of other jobs. Of two ways for the same thing, only one can be on."
        + split
        + "\n")
}

fn left_out(loss: &str) -> String {
    loss.strip_suffix(" are missing").unwrap_or(loss).to_string()
}

const PROOF: &str = "https://github.com/versatile-sh/ai-tool-bench/blob/main/";

/// The page of a test. The test of reading has no page among the results, because it proves no saving.
fn proof_of(test: &str) -> String {
    if evidence::READINGS.contains(&test) {
        format!("{PROOF}sessions/{test}-result/README.md")
    } else {
        format!("{PROOF}results/{test}.md")
    }
}

/// Takes the yes of a person. It counts only with the exact words of the loss, and for one way of a function.
fn accept(store: &Store, line: &str) -> Result<String> {
    let (id, said) = line.split_once(": ").ok_or("write it like this: accept 'FUNCTION: LOSS'")?;
    if let Some(done) = sentence::accept(store, id, said) {
        return Ok(done? + &claude::follow(store, &sentence::hooks(store))?);
    }
    let mut state = store.state()?;
    let all = store.status(&state)?;
    let found = all.iter().find(|s| s.id == id).ok_or_else(|| unknown(id))?;
    let Some(offer) = &found.offer else { return Err(format!("{id} does not wait for a yes: {}", found.why)) };
    if said != offer.loss {
        return Err(format!("these are not the words of its loss. The whole line is:\n  {}", offer.yes(id)));
    }
    let other_pages = |s: &Status| s.keeps_fields() != found.keeps_fields();
    let same = |s: &&Status| {
        s.id != id && s.on && !other_pages(s) && s.offer.as_ref().is_some_and(|o| o.function == offer.function)
    };
    if let Some(other) = all.iter().find(same) {
        return Err(format!("{0} is on for the same thing. Take it back first: {NAME} accept --not {0}", other.id));
    }
    state.by_hand.remove(id);
    state.accepted.insert(id.into(), said.into());
    let others = one_start(&all, &mut state, id);
    store.enter(&state, &format!("accept {id}"))?;
    Ok(stands(store, &state, id)? + &others)
}

/// Claude Code starts in one way only, so a start that a person turns on takes the place of the other one.
fn one_start(all: &[Status], state: &mut State, id: &str) -> String {
    let starts = |s: &&Status| s.is_for_start();
    if !all.iter().filter(starts).any(|s| s.id == id) {
        return String::new();
    }
    let mut text = String::new();
    for other in all.iter().filter(starts).filter(|s| s.on && s.id != id) {
        state.by_hand.insert(other.id.clone(), false);
        state.accepted.remove(&other.id);
        text += &format!("{} is off now, because Claude Code starts in one way only.\n", other.id);
    }
    text
}

fn refuse(store: &Store, id: &str) -> Result<String> {
    if let Some(done) = sentence::refuse(store, id) {
        return Ok(done? + &claude::follow(store, &sentence::hooks(store))?);
    }
    let mut state = store.state()?;
    if state.accepted.remove(id).is_none() {
        return Err(format!("you accepted no loss of {id}"));
    }
    store.enter(&state, &format!("accept --not {id}"))?;
    stands(store, &state, id)
}

fn make_table(source: &str, units: &str) -> Result<String> {
    let folder = std::fs::read_dir(units).doing("cannot read the units")?;
    let mut places: Vec<_> =
        folder.flatten().map(|f| f.path()).filter(|p| p.extension() == Some("toml".as_ref())).collect();
    places.sort();
    let units = places.iter().map(|p| unit::Unit::read(p)).collect::<Result<Vec<_>>>()?;
    evidence::make_table(Path::new(source), &units)?.print()
}

fn setup(store: &Store, options: &[&str]) -> Result<String> {
    if options.iter().any(|o| !["--yes", "--anyway"].contains(o)) {
        return Err("setup knows --yes and --anyway".into());
    }
    let all = store.status(&store.state()?)?;
    let on = all.iter().filter(|s| s.on).count();
    let change = claude::setup(&sentence::hooks(store))?;
    if change.is_nothing() {
        return Ok("The setup is already there.\n".into());
    }
    let mut text = format!("{}\n{}", change.path.display(), change.show());
    for note in &change.notes {
        text += &format!("Note: {note}\n");
    }
    if on == 0 && sentence::hooks(store).is_empty() && !options.contains(&"--anyway") {
        return Ok(
            text + "\nNothing is switched on, so this would cost time and change nothing. Nothing was written. Add --anyway to do it.\n"
        );
    }
    if !options.contains(&"--yes") {
        return Ok(text + "\nThis is a preview. Nothing was written. Add --yes to do it.\n");
    }
    change.make(store, true)?;
    Ok(format!("{text}\nDone. It counts from the next session on. `{NAME} removal` takes it back.\n"))
}

fn removal(store: &Store, options: &[&str]) -> Result<String> {
    if options.iter().any(|o| *o != "--yes") {
        return Err("removal knows --yes".into());
    }
    let change = claude::removal(store)?;
    if change.is_nothing() {
        return Ok("The settings hold nothing of this program.\n".into());
    }
    let mut text = format!("{}\n{}", change.path.display(), change.show());
    for note in &change.notes {
        text += &format!("Note: {note}\n");
    }
    if !options.contains(&"--yes") {
        return Ok(text + "\nThis is a preview. Nothing was written. Add --yes to do it.\n");
    }
    change.make(store, false)?;
    Ok(text
        + &format!(
            "\nDone. Units, tables and the ledger stay in {}; delete that folder to remove them too.\n",
            store.root.display()
        ))
}
