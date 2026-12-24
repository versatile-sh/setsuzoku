//! Writes the tables of the README and the numbers of the design from a table of choices, so that no number is typed by hand.

use crate::table::{Offer, Switch, Table, Win};
use crate::text::NAME;
use std::fmt::Write;

const UNTOUCHED: [(&str, &str); 9] = [
    ("no-quality", "it loses information"),
    ("no-saving", "it saves nothing that is proven"),
    ("simpler-way", "a plain way does as well"),
    ("luck", "its win could be luck"),
    ("mixed", "only a test of several things at once has measured it"),
    ("first-part", "its test with whole jobs is not complete yet"),
    ("named-loss", "it leaves something out, and whole jobs were still cheaper and as good: it waits for your yes"),
    ("own-way", "it won in whole jobs, and our way of calling it is not tested yet"),
    ("no-test", "no test has measured it"),
];

const PASTED: &str = ", pasted";

pub fn print(table: &Table) -> String {
    let mut text = String::new();
    let on: Vec<(&Switch, &Win)> =
        table.switches.iter().filter(|s| s.on).filter_map(|s| Some((s, s.win.as_ref()?))).collect();
    if !on.is_empty() {
        text += "| On today | Runs in its place | Gain |\n| --- | --- | --- |\n";
        for (_, win) in &on {
            let [total, typical] = win.change.in_words();
            let gain = if win.is_of_whole_jobs() {
                format!("whole jobs cost **{total}**; a typical job {typical}")
            } else {
                format!("**{total}** to read; a typical output {typical}")
            };
            let place = match win.command.strip_prefix("pasted ") {
                Some(kind) => format!("{} that you paste", kind.to_uppercase()),
                None => format!("`{}`", win.command),
            };
            let _ = writeln!(text, "| {place} | `{}` | {gain} |", win.runs);
        }
        text += "\n";
    }
    let mut offers: Vec<(&Switch, &Offer)> =
        table.switches.iter().filter_map(|s| Some((s, s.offer.as_ref()?))).collect();
    offers.retain(|(_, offer)| offer.function.ends_with(PASTED));
    offers.sort_by(|a, b| a.1.change.total().total_cmp(&b.1.change.total()));
    if !offers.is_empty() {
        text += "| Text that you paste | Way | Whole jobs cost | A typical job | What it leaves out |\n| --- | --- | ---: | ---: | --- |\n";
        for (switch, offer) in offers {
            let what = offer.function.trim_end_matches(PASTED);
            let what = what.strip_prefix("read ").unwrap_or(what);
            let lost = offer.loss.strip_suffix(" are missing").unwrap_or(&offer.loss);
            let [total, typical] = offer.change.in_words();
            let _ = writeln!(text, "| {what} | `{}` | **{total}** | {typical} | {lost} |", switch.id);
        }
        text += "\n";
    }
    let taken = |command: &str| on.iter().any(|(_, win)| win.command == command);
    let mut wins: Vec<(&Switch, &Win)> =
        table.switches.iter().filter(|s| !s.on).filter_map(|s| Some((s, s.win.as_ref()?))).collect();
    wins.sort_by(|a, b| a.1.change.typical().total_cmp(&b.1.change.typical()));
    text += "| Command | Runs in its place | To read | A typical output | If that program is missing |\n| --- | --- | ---: | ---: | --- |\n";
    let mut first: Vec<&Win> = Vec::new();
    for (_, win) in wins.iter().filter(|(_, win)| !taken(&win.command)) {
        if !first.iter().any(|told| told.command == win.command) {
            first.push(win);
        }
    }
    first.sort_by(|a, b| a.change.total().total_cmp(&b.change.total()));
    for win in first {
        let next = wins.iter().filter(|(_, w)| w.command == win.command).nth(1);
        let next =
            next.map_or("nothing changes".into(), |(_, w)| format!("`{}`, {} to read", w.runs, w.change.in_words()[0]));
        let [total, typical] = win.change.in_words();
        let _ = writeln!(text, "| `{}` | `{}` | **{total}** | {typical} | {next} |", win.command, win.runs);
    }
    text += "\n| What stays untouched | Why |\n| --- | --- |\n";
    let row = |all: &[&Switch], why: &str| {
        let names: Vec<_> = all.iter().map(|s| format!("`{}`", s.id)).collect();
        format!("| {} | {why} |\n", names.join(", "))
    };
    let off: Vec<&Switch> = table.switches.iter().filter(|s| !s.on).collect();
    for (reason, why) in UNTOUCHED {
        let all: Vec<&Switch> = off.iter().copied().filter(|s| s.win.is_none() && s.reason == reason).collect();
        if !all.is_empty() {
            text += &row(&all, why);
        }
    }
    let behind: Vec<&Switch> =
        off.iter().copied().filter(|s| s.win.as_ref().is_some_and(|win| taken(&win.command))).collect();
    if !behind.is_empty() {
        text += &row(&behind, "another way is on for the same command");
    }
    let known = |s: &&&Switch| s.win.is_some() || UNTOUCHED.iter().any(|(reason, _)| s.reason == *reason);
    let rest: Vec<&Switch> = off.iter().filter(|s| !known(s)).copied().collect();
    if !rest.is_empty() {
        text += &row(&rest, &format!("`{NAME} list` says why"));
    }
    if !table.tested.is_empty() {
        text += "\n| Tested, but this program cannot call it | For what | Result |\n| --- | --- | --- |\n";
        for one in &table.tested {
            let why = UNTOUCHED.iter().find(|(reason, _)| one.reason == *reason).map_or(one.verdict(), |(_, why)| why);
            let _ = writeln!(text, "| {} | {} | {why} |", one.tool, one.function);
        }
    }
    text
}

/// The sentence of the design about today, with every number counted from the table.
pub fn today(table: &Table) -> String {
    let count = |wanted: &dyn Fn(&Switch) -> bool| table.switches.iter().filter(|s| wanted(s)).count();
    let on: Vec<String> = table.switches.iter().filter(|s| s.on).map(|s| format!("`{}`", s.id)).collect();
    let on = if on.is_empty() { "none".into() } else { format!("{} ({})", on.len(), on.join(", ")) };
    format!(
        "Today the table switches on {on} of {} functions. {} more are proven shorter on their command and wait for \
         whole jobs or for `policy commands`. {} made whole jobs cheaper, leave something out and wait for a yes.\n",
        table.switches.len(),
        count(&|s| !s.on && s.win.is_some()),
        count(&|s| s.offer.is_some()),
    )
}
