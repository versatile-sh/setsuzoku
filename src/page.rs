//! Writes the two tables of the README from a table of choices, so that no number there is typed by hand.

use crate::table::{Switch, Table, Win};
use std::fmt::Write;

const UNTOUCHED: [(&str, &str); 6] = [
    ("no-quality", "it loses information"),
    ("no-saving", "it saves nothing that is proven"),
    ("simpler-way", "a plain way does as well"),
    ("luck", "its win could be luck"),
    ("named-loss", "it leaves something out, and whole jobs were still cheaper and as good: it waits for your yes"),
    ("no-test", "no test has measured it"),
];

pub fn print(table: &Table) -> String {
    let mut wins: Vec<(&Switch, &Win)> = table.switches.iter().filter_map(|s| Some((s, s.win.as_ref()?))).collect();
    wins.sort_by(|a, b| a.1.percent().total_cmp(&b.1.percent()));
    let mut text = String::from(
        "| Command | Runs in its place | Shorter by | If that program is missing |\n| --- | --- | ---: | --- |\n",
    );
    let mut told: Vec<&str> = Vec::new();
    for (_, win) in &wins {
        if told.contains(&win.command.as_str()) {
            continue;
        }
        told.push(&win.command);
        let next = wins.iter().filter(|(_, w)| w.command == win.command).nth(1);
        let next = next.map_or("nothing changes".into(), |(_, w)| format!("`{}`, {}", w.runs, shorter(w)));
        let _ = writeln!(text, "| `{}` | `{}` | **{}** | {next} |", win.command, win.runs, shorter(win));
    }
    text += "\n| What stays untouched | Why |\n| --- | --- |\n";
    let on = table.switches.iter().filter(|s| s.on || s.win.is_some());
    let mut left = table.switches.len() - on.count();
    let row = |all: &[&Switch], why: &str| {
        let names: Vec<_> = all.iter().map(|s| format!("`{}`", s.id)).collect();
        format!("| {} | {why} |\n", names.join(", "))
    };
    for (reason, why) in UNTOUCHED {
        let all: Vec<&Switch> =
            table.switches.iter().filter(|s| !s.on && s.win.is_none() && s.reason == reason).collect();
        if !all.is_empty() {
            left -= all.len();
            text += &row(&all, why);
        }
    }
    if left > 0 {
        let known = |s: &&Switch| s.on || s.win.is_some() || UNTOUCHED.iter().any(|(reason, _)| s.reason == *reason);
        let all: Vec<&Switch> = table.switches.iter().filter(|s| !known(s)).collect();
        text += &row(&all, "`ai-tool-select list` says why");
    }
    text
}

fn shorter(win: &Win) -> String {
    format!("{}%", win.change.trim_start_matches('-'))
}
