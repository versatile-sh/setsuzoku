//! The upper part of the page: every tool that this program brings together, what is on, and the command that changes it.

use crate::begin::{Look, Part};
use crate::board::{Board, Form, Group, Row};
use crate::category::Category;
use crate::report::escaped;
use crate::store::Store;
use crate::text::NAME;
use crate::{claude, ledger, sentence};
use std::collections::BTreeMap;
use std::fmt::Write;

const MARK: &str = "<svg viewBox=\"0 0 32 32\" aria-hidden=\"true\"><path d=\"M20 12H19.5A7.5 7.5 0 0 0 12 19.5V20H4A2 2 0 0 1 2 18V12.5A7.5 7.5 0 0 1 9.5 5H12.5A7.5 7.5 0 0 1 20 12Z\"/><path d=\"M20 12H28A2 2 0 0 1 30 14V19.5A7.5 7.5 0 0 1 22.5 27H19.5A7.5 7.5 0 0 1 12 20H12.5A7.5 7.5 0 0 0 20 12.5Z\"/></svg>";

/// The scenes of the moving picture. The style knows this number.
const SCENES: usize = 3;

/// The commands that a person uses most, in a word or two, with the words after the name of the program.
const COMMANDS: [(&str, &str); 7] = [
    ("Set up what we recommend", "start"),
    ("Open the screen", ""),
    ("Shorten the clipboard", "paste --clipboard"),
    ("Every job", "list"),
    ("Saved today", "gain"),
    ("Undo", "back"),
    ("This page again", "page"),
];

fn icon(category: Option<Category>) -> String {
    let path = match category {
        Some(Category::WebPage) => include_str!("look/webpage.path"),
        Some(Category::Data) => include_str!("look/data.path"),
        Some(Category::Code) => include_str!("look/code.path"),
        Some(Category::Paste) => include_str!("look/paste.path"),
        Some(Category::Start) => include_str!("look/start.path"),
        Some(Category::Writes) => include_str!("look/writes.path"),
        Some(Category::Output) | None => include_str!("look/output.path"),
    };
    format!("<svg class=\"icon\" viewBox=\"0 0 256 256\" aria-hidden=\"true\"><path d=\"{path}\"/></svg>")
}

fn line(words: &str) -> String {
    format!("<code class=\"cmd\">{}</code>", escaped(format!("{NAME} {words}").trim_end()))
}

/// Everything above the numbers of this computer.
pub fn write(text: &mut String, store: &Store, board: &Board, to_add: &[Row], look: Option<&Look>) {
    let on = board.count(Group::On);
    let mut tools: Vec<&str> = board.rows.iter().chain(to_add).map(|row| row.tool.as_str()).collect();
    tools.sort_unstable();
    tools.dedup();
    let _ = writeln!(
        text,
        "<div class=\"top\"><span class=\"name\">{MARK}Setsuzoku</span><small>{}</small></div>\n\
         <div class=\"hero\"><h1>Claude reads less, <mark>you pay less</mark></h1></div>",
        env!("CARGO_PKG_VERSION"),
    );
    if let Some(look) = look {
        begin(text, look, to_add);
    }
    show(text, board, to_add);
    let _ = writeln!(
        text,
        "<p class=\"count\">{} in one place, {on} {} on</p>",
        counted(tools.len(), "tool"),
        if on == 1 { "job" } else { "jobs" },
    );
    if board.off {
        let _ = writeln!(text, "<p class=\"warn-note\">Everything is off now. Turn it on again: {}</p>", line("on"));
    }
    if let Some(why) = &board.broken {
        let _ = writeln!(text, "<p class=\"warn-note\">The table cannot be read: {}</p>", escaped(why));
    }
    let offered: Vec<&str> =
        look.map_or_else(Vec::new, |look| look.offers_to_add().iter().map(|w| w.id.as_str()).collect());
    let (offered, to_add): (Vec<&Row>, Vec<&Row>) = to_add.iter().partition(|row| offered.contains(&row.id.as_str()));
    let count = |group| board.count(group) + if group == Group::Asks { offered.len() } else { 0 };
    let groups = [(Group::On, "on"), (Group::Asks, "asks"), (Group::Waits, "waits"), (Group::Off, "off")];
    *text += "<ul class=\"jump\">\n";
    for (group, id) in groups.iter().filter(|(group, _)| count(*group) > 0) {
        let _ = writeln!(
            text,
            "<li><a href=\"#{id}\"><span class=\"dot {id}\"></span>{} <b>{}</b></a></li>",
            title(*group),
            count(*group)
        );
    }
    let missing = by_tool(&to_add);
    if !missing.is_empty() {
        let _ = writeln!(text, "<li><a href=\"#add\">Not added yet <b>{}</b></a></li>", missing.len());
    }
    *text += "</ul>\n<div class=\"sides\"><main>\n";
    if board.rows.is_empty() {
        *text += "<section class=\"card\"><h2>No tool is installed yet</h2></section>\n";
    }
    for (group, id) in groups {
        let rows: Vec<&Row> = board.rows.iter().filter(|row| row.group == group).collect();
        let more: &[&Row] = if group == Group::Asks { &offered } else { &[] };
        if rows.is_empty() && more.is_empty() {
            continue;
        }
        let form = if group == Group::Off { "pills" } else { "ways" };
        let _ = writeln!(
            text,
            "<section class=\"card\" id=\"{id}\"><header><span class=\"dot {id}\"></span><h2>{}</h2></header><div class=\"{form}\">",
            title(group)
        );
        for row in rows {
            way(text, row, &switch(row));
        }
        for row in more {
            way(text, row, &(line(&format!("unit add {}", row.tool)) + &switch(row)));
        }
        *text += "</div></section>\n";
    }
    add(text, &missing);
    *text += "</main><aside class=\"side\">\n";
    settings(text, store, board);
    commands(text);
    *text += "</aside></div>\n";
}

fn title(group: Group) -> &'static str {
    if group == Group::Asks { "Saves, asks you first" } else { group.title() }
}

/// The one command, as long as it has something to do: what is proven stands open, and the rest opens with a click.
fn begin(text: &mut String, look: &Look, to_add: &[Row]) {
    let missing = look.missing();
    if missing.is_empty() {
        return;
    }
    let _ = writeln!(
        text,
        "<section class=\"card begin\" id=\"start\"><header><h2>One command sets it up</h2>{}</header><div class=\"ways\">",
        line("start")
    );
    let icon_of = |id: &str| icon(to_add.iter().find(|row| row.id == id).and_then(|row| row.category));
    for way in missing.iter().filter(|way| way.part == Part::Proven) {
        let saves = way.saves.as_deref().unwrap_or("proven");
        let _ = writeln!(
            text,
            "<p>{}<b>{}</b><span class=\"badge good\">{}</span></p>",
            icon_of(&way.id),
            escaped(&way.title),
            escaped(saves.strip_prefix("whole jobs cost ").unwrap_or(saves))
        );
    }
    *text += "</div><div class=\"pills\">\n";
    let together: Vec<&str> =
        missing.iter().filter(|way| way.part == Part::Together).map(|way| way.title.as_str()).collect();
    let offers: Vec<&str> = look.offers_to_add().iter().map(|way| way.title.as_str()).collect();
    for (dot, title, about, ways) in [
        (
            "on",
            "Measured together",
            "Only the whole set was measured. No saving is proven for one of these alone.",
            together,
        ),
        ("asks", "Asks you first", "Each saves and leaves something out.", offers),
    ] {
        if ways.is_empty() {
            continue;
        }
        let _ = write!(
            text,
            "<details><summary><span class=\"dot {dot}\"></span><b>{title} {}</b></summary><div class=\"more\"><p>{about}</p>",
            ways.len()
        );
        for way in ways {
            let _ = write!(text, "<p>{}</p>", escaped(&capital(way)));
        }
        *text += "</div></details>\n";
    }
    *text += "</div></section>\n";
}

/// The purpose as a moving picture: a long text goes in, the tool that won takes it, and Claude gets a shorter one.
/// Each tool in it made whole jobs cheaper in our tests.
fn show(text: &mut String, board: &Board, to_add: &[Row]) {
    let mut cases: Vec<(&Row, &str)> = Vec::new();
    for row in board.rows.iter().chain(to_add) {
        let good = matches!(row.group, Group::On | Group::Asks) && row.gain.as_ref().is_some_and(|gain| gain.jobs);
        let new = !cases.iter().any(|(known, _)| known.command == row.command);
        if let Some(kind) = row.command.strip_prefix("paste ").filter(|_| good && new && row.form == Form::Paste) {
            cases.push((row, kind.strip_prefix("a ").unwrap_or(kind)));
        }
    }
    if cases.is_empty() {
        return;
    }
    *text += "<div class=\"show\" role=\"img\" aria-label=\"You paste a long text, Setsuzoku hands it to the tool that won, \
              and Claude reads a shorter one\"><div class=\"lane\"><i class=\"road\"></i>\n";
    for (place, (row, kind)) in cases.iter().cycle().take(SCENES).enumerate() {
        let gain = row.gain.as_ref().map_or(String::new(), |gain| gain.total.replace(" less", " cheaper"));
        let sheet = |class: &str, lines: usize| {
            let head = format!("{}<b>{}</b>", icon(row.category), escaped(&capital(kind)));
            format!("<span class=\"sheet {class}\"><span>{head}</span>{}</span>", "<i></i>".repeat(lines))
        };
        let _ = writeln!(
            text,
            "<div style=\"--at:{place}\">{}{}<span class=\"picked\">{}</span>{}<span class=\"badge {}\">{}</span></div>",
            sheet("from stays", 9),
            sheet("from", 9),
            escaped(&row.tool),
            sheet("to", 3),
            if row.group == Group::On { "good" } else { "mid" },
            escaped(&gain),
        );
    }
    let _ = writeln!(
        text,
        "<span class=\"hub\">{MARK}</span></div><div class=\"feet\"><span>You paste</span><span>Setsuzoku picks the tool</span>\
         <span>Claude reads</span></div></div>"
    );
}

fn counted(count: usize, thing: &str) -> String {
    format!("{count} {thing}{}", if count == 1 { "" } else { "s" })
}

fn by_tool<'a>(rows: &[&'a Row]) -> BTreeMap<&'a str, Vec<&'a Row>> {
    let mut tools: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for row in rows {
        tools.entry(&row.tool).or_default().push(row);
    }
    tools
}

/// One line with a picture. Everything else opens with a click.
fn way(text: &mut String, row: &Row, command: &str) {
    let title = row.title.as_deref().unwrap_or(&row.command);
    let _ = write!(text, "<details><summary>{}<b>{}</b>", icon(row.category), escaped(title));
    gain(text, row);
    let _ = write!(
        text,
        "</summary><div class=\"more\"><p><span class=\"tag\">{}{}</span></p>",
        escaped(&row.tool),
        if row.ours { ", ours" } else { "" }
    );
    if !matches!(row.form, Form::Paste | Form::Session) {
        let _ = write!(text, "<p>For <code>{}</code></p>", escaped(&row.command));
    }
    if let Some(problem) = &row.problem {
        let _ = write!(text, "<p class=\"bad\">Cannot run: {}</p>", escaped(problem));
    } else if row.loss.is_some() {
        let _ = write!(text, "<p>Leaves out: {}.</p>", escaped(&row.lost));
    } else {
        let _ = write!(text, "<p>{}.</p>", escaped(&capital(row.short)));
    }
    if let Some((with, without, of)) = row.right {
        let _ = write!(text, "<p>Right answers: {with} of {of} with it, {without} without.</p>");
    }
    if let Some(gain) = &row.gain {
        let what = if gain.jobs { "The price of a whole job" } else { "The text to read" };
        let _ = write!(text, "<p>{what}: {}.</p>", escaped(&gain.total));
    }
    let _ = writeln!(text, "{command}</div></details>");
}

/// Green only where whole jobs proved it and nothing is left out.
fn gain(text: &mut String, row: &Row) {
    if row.problem.is_some() {
        *text += "<span class=\"badge bad\">Cannot run</span>";
        return;
    }
    let Some(gain) = &row.gain else {
        if row.group != Group::Off {
            let _ = write!(text, "<span class=\"badge\">{}</span>", capital(row.brief.unwrap_or_default()));
        }
        return;
    };
    let class = match row.group {
        Group::On if gain.jobs => " good",
        Group::Asks => " mid",
        _ => "",
    };
    let whole = gain.left.max(100.0);
    let _ = write!(
        text,
        "<span class=\"bars\"><i style=\"width:{:.0}%\"></i><i style=\"width:{:.0}%\"></i></span><span class=\"badge{class}\">{}</span>",
        10_000.0 / whole,
        100.0 * gain.left / whole,
        escaped(&gain.total),
    );
}

fn switch(row: &Row) -> String {
    let id = &row.id;
    match (row.group, &row.yes) {
        _ if row.problem.is_some() => line(&format!("unit add {}", row.tool)),
        _ if row.hand.is_some() => line(&format!("switch {id} auto")),
        (Group::On, _) => line(&format!("switch {id} off")),
        (Group::Asks, Some(yes)) => format!("<code class=\"cmd\">{}</code>", escaped(yes)),
        _ => line(&format!("switch {id} on")),
    }
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().collect::<String>() + letters.as_str())
}

fn add(text: &mut String, tools: &BTreeMap<&str, Vec<&Row>>) {
    if tools.is_empty() {
        return;
    }
    *text += "<section class=\"card\" id=\"add\"><header><h2>Not added yet</h2></header><div class=\"pills\">\n";
    let order = |rows: &[&Row]| rows.iter().map(|row| row.group).min().unwrap_or(Group::Off);
    let mut sorted: Vec<_> = tools.iter().collect();
    sorted.sort_by_key(|(name, rows)| (order(rows), **name));
    for (name, rows) in sorted {
        let (said, dot) = match order(rows) {
            Group::On => ("Would be on.", "on"),
            Group::Asks => ("Would ask you first.", "asks"),
            Group::Waits => ("Would wait for a last proof.", "waits"),
            Group::Off => ("Would stay off.", "off"),
        };
        let _ = write!(
            text,
            "<details><summary><span class=\"dot {dot}\"></span>{}<b>{}</b></summary><div class=\"more\"><p>{said}</p>",
            icon(rows[0].category),
            escaped(name),
        );
        for row in rows {
            let _ = write!(text, "<p>{}</p>", escaped(&capital(row.title.as_deref().unwrap_or(&row.command))));
        }
        let _ = writeln!(text, "{}</div></details>", line(&format!("unit add {name}")));
    }
    *text += "</div></section>\n";
}

fn settings(text: &mut String, store: &Store, board: &Board) {
    let hooks = claude::setup(&sentence::hooks(store)).map(|change| change.is_nothing());
    let counting = !ledger::is_off(store);
    let table = board.table.as_ref().map_or("none", |(version, _)| version);
    let connected = hooks == Ok(true);
    let rows = [
        ("Setsuzoku", !board.off, "", if board.off { "on" } else { "off" }),
        (
            "Claude Code",
            connected,
            "The plugin connects by itself, and then this stays off.",
            if connected { "removal" } else { "setup" },
        ),
        ("Only what is proven", !board.commands, "", if board.commands { "policy proven" } else { "policy commands" }),
        ("Count the savings", counting, "", if counting { "ledger off" } else { "ledger on" }),
    ];
    *text += "<section class=\"card\"><header><h2>Settings</h2></header><div class=\"ways set\">\n";
    for (name, on, note, words) in rows {
        let note = if note.is_empty() || on { String::new() } else { format!("<p>{note}</p>") };
        let _ = writeln!(
            text,
            "<details><summary><b>{name}</b><span class=\"knob{}\" role=\"img\" aria-label=\"{}\"></span></summary>\
             <div class=\"more\">{note}{}</div></details>",
            if on { " yes" } else { "" },
            if on { "on" } else { "off" },
            line(words)
        );
    }
    let _ = writeln!(
        text,
        "<details><summary><b>Tests</b><span class=\"badge\">{}</span></summary><div class=\"more\"><p>Table {}</p>{}</div></details>",
        escaped(board.tested.as_deref().unwrap_or("none")),
        escaped(table),
        line("table use")
    );
    *text += "</div></section>\n";
}

fn commands(text: &mut String) {
    *text += "<section class=\"card\"><header><h2>Commands</h2></header><dl class=\"list\">\n";
    for (about, words) in COMMANDS {
        let _ = writeln!(text, "<dt>{about}</dt><dd>{}</dd>", line(words));
    }
    *text += "</dl></section>\n";
}
