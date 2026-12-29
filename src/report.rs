//! The one page of this program: its tools, and below them what the ledger counted. A single file with its own style,
//! which loads nothing. It is written again after new calls, and a reload shows them.

use crate::begin::Look;
use crate::board::Board;
use crate::ledger::{self, BYTES_TO_A_TOKEN, Call, End, Ledger, Sum};
use crate::overview;
use crate::store::Store;
use crate::table::{Switch, Table};
use crate::text::{NAME, Result, write_whole};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

const LAST: usize = 20;

const STYLE: &str = concat!(include_str!("look/fonts.css"), include_str!("look/page.css"));

/// Writes the page in one step and says where it is.
pub fn write(store: &Store) -> Result<PathBuf> {
    let place = store.root.join("page.html");
    let table = store.state().ok().and_then(|state| store.table_to_replace(&state));
    let mut top = String::new();
    match Board::checked(store) {
        Ok(board) => overview::write(&mut top, store, &board, &Board::to_add(store), Look::new(store).ok().as_ref()),
        Err(why) => top = format!("<p class=\"warn-note\">{}</p>\n", escaped(&why)),
    }
    let text = page(&top, &ledger::read(&store.root), table.as_ref(), ledger::now(), ledger::is_off(store));
    write_whole(&place, text.as_bytes())?;
    Ok(place)
}

fn page(top: &str, kept: &Ledger, table: Option<&Table>, now: u64, off: bool) -> String {
    let (today, clock) = ledger::day_and_clock(now);
    let (ways, of_today) = (kept.ways(), kept.of_day(&today));
    let mut all = Sum::default();
    for sum in ways.values() {
        all.join(sum);
    }

    let mut text = format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
         <title>{NAME}</title>\n\
         <style>{STYLE}</style></head><body>\n{top}\
         <section class=\"card use\" id=\"use\"><details><summary><h2>On this computer</h2>{}</summary>\n\
         <p class=\"soft\">Counted here, never sent anywhere. Written {today} {clock}.</p>\n",
        picture(&all)
    );
    if off {
        let _ = writeln!(text, "<p class=\"warn\">The ledger is off: new calls are not counted.</p>");
    }
    if all.calls() == 0 {
        text += "<p>Nothing was counted yet.</p>\n</details></section></body></html>\n";
        return text;
    }
    let _ = writeln!(
        text,
        "<p class=\"total\"><strong class=\"{}\">{} bytes shorter today</strong> \
         <strong>{} bytes in all</strong> <span>from {} to {} bytes</span></p>\n\
         <p class=\"soft\">About {} tokens in all. This is an estimate ({BYTES_TO_A_TOKEN} bytes to a token), \
         not a count.</p>",
        if saved(&of_today).starts_with('-') { "bad" } else { "" },
        saved(&of_today),
        saved(&all),
        number(all.before),
        number(all.after),
        number(all.before.saturating_sub(all.after) / BYTES_TO_A_TOKEN),
    );
    if all.avoided > 0 {
        let _ = writeln!(
            text,
            "<p class=\"soft\">{} bytes were kept out: a way made a longer text there, and the original was given.</p>",
            number(all.avoided)
        );
    }
    let unmeasured = all.of(End::Given);
    if unmeasured > 0 {
        let _ = writeln!(
            text,
            "<p class=\"soft\">{} calls are not measured here and are in no total: the size of the original is not known.</p>",
            number(unmeasured)
        );
    }
    ways_of(&mut text, &ways);
    measured(&mut text, &ways, table);
    last(&mut text, &kept.calls);
    text += "</details></section></body></html>\n";
    text
}

/// The two bars of everything that was counted, and the change.
fn picture(all: &Sum) -> String {
    if all.before == 0 {
        return "<span class=\"badge\">nothing yet</span>".into();
    }
    let whole = all.before.max(all.after) as f64 / 100.0;
    let less = 100.0 - 100.0 * all.after as f64 / all.before as f64;
    format!(
        "<span class=\"bars\"><i style=\"width:{:.0}%\"></i><i style=\"width:{:.0}%\"></i></span><span class=\"badge\">{:.0}% {}</span>",
        all.before as f64 / whole,
        all.after as f64 / whole,
        less.abs(),
        if less < 0.0 { "longer" } else { "shorter" }
    )
}

/// Bytes that are less to read. A minus says that there is more to read.
fn saved(sum: &Sum) -> String {
    match sum.before.checked_sub(sum.after) {
        Some(less) => number(less),
        None => format!("-{}", number(sum.after - sum.before)),
    }
}

fn ways_of(text: &mut String, ways: &BTreeMap<&str, Sum>) {
    *text += "<div><h3>Each way</h3>\n<table><thead><tr><th>Way</th><th>Calls</th><th>Before</th><th>After</th>\
              <th>Change</th><th>Did not help</th></tr></thead><tbody>\n";
    for (way, sum) in ways {
        let failed = sum.of(End::Failed);
        let not = sum.of(End::Same) + failed;
        let fails_often = failed > 0 && failed * 5 >= sum.calls();
        let longer = sum.after > sum.before;
        let row = match () {
            () if longer || fails_often => " class=\"bad-row\"",
            () if not * 2 > sum.calls() => " class=\"warn-row\"",
            () => "",
        };
        let [before, after, change] = match sum.before {
            0 => ["not measured here"; 3].map(String::from),
            _ => [bytes(sum.before), bytes(sum.after), change(sum.before, sum.after)],
        };
        let mut help = match not {
            0 => "0".to_string(),
            _ => format!(
                "<span class=\"{}\">{} of {}{}</span>",
                if fails_often { "bad" } else { "warn" },
                number(not),
                number(sum.calls()),
                if fails_often { ", fails often" } else { "" },
            ),
        };
        if failed > 0 {
            let _ = write!(help, " <small>({} failed)</small>", number(failed));
        }
        if sum.avoided > 0 {
            let _ = write!(help, " <small>({} longer, not given)</small>", bytes(sum.avoided));
        }
        let _ = writeln!(
            text,
            "<tr{row}><td>{}</td><td data-label=\"Calls\">{}</td><td data-label=\"Before\">{before}</td>\
             <td data-label=\"After\">{after}</td><td data-label=\"Change\">{change}</td>\
             <td data-label=\"Did not help\"><span>{help}</span></td></tr>",
            escaped(way),
            number(sum.calls()),
        );
    }
    *text += "</tbody></table></div>\n";
}

fn change(before: u64, after: u64) -> String {
    let percent = 100.0 * (after as f64 - before as f64) / before as f64;
    match percent.abs().round() as u64 {
        0 => "the same".to_string(),
        n if percent < 0.0 => format!("<span class=\"good\">{n}% shorter</span>"),
        n => format!("<span class=\"bad\">{n}% longer</span>"),
    }
}

/// What the table in use says about whole jobs with the ways that ran here. None of it was counted here.
fn measured(text: &mut String, ways: &BTreeMap<&str, Sum>, table: Option<&Table>) {
    let Some(table) = table else { return };
    let mut rows = String::new();
    for way in ways.keys() {
        let of_way =
            |s: &&Switch| s.id == *way || s.on && s.id.strip_prefix(way).is_some_and(|rest| rest.starts_with('.'));
        let Some(said) = table.switches.iter().filter(of_way).find_map(|s| {
            let change = s.offer.as_ref().map(|offer| &offer.change);
            let change = change.or(s.win.as_ref().filter(|win| win.is_of_whole_jobs()).map(|win| &win.change));
            let told = s.why.split_once(". The proof").filter(|(told, _)| told.starts_with("Whole jobs cost "));
            match change {
                Some(change) => {
                    let [total, typical] = change.in_words();
                    Some(format!("Whole jobs cost {total}, a typical one {typical}"))
                }
                None => told.map(|(told, _)| told.to_string()),
            }
        }) else {
            continue;
        };
        let _ = writeln!(rows, "<p><strong>{}</strong>: {}.</p>", escaped(way), escaped(&said));
    }
    if !rows.is_empty() {
        let invented = if table.invented { " This table is invented and proves nothing." } else { "" };
        let _ = writeln!(
            text,
            "<div><h3>In whole jobs our tests measured</h3>\n<p class=\"soft\">From the table in use, not from the calls \
             on this computer.{invented}</p>\n{rows}</div>"
        );
    }
}

fn last(text: &mut String, calls: &[Call]) {
    if calls.is_empty() {
        return;
    }
    *text += "<div><h3>Last calls</h3>\n<table class=\"last\"><thead><tr><th>When</th><th>Way</th><th>Before</th><th>After</th>\
              <th>Result</th><th>Took</th></tr></thead><tbody>\n";
    for call in calls.iter().rev().take(LAST) {
        let (day, clock) = ledger::day_and_clock(call.time);
        let size = |n: Option<u64>| n.map_or("not measured here".to_string(), bytes);
        let (class, result) = match (call.before, call.after, call.end) {
            (Some(before), Some(after), _) if after > before => ("bad", "longer".to_string()),
            (_, _, End::Shorter) => ("good", "shorter".to_string()),
            (_, _, End::Same) if call.avoided() > 0 => {
                ("warn", format!("would have been {} longer, original given", bytes(call.avoided())))
            }
            (_, _, End::Same) => ("warn", "not shorter, original given".to_string()),
            (_, _, End::Failed) => ("bad", "tool failed, original given".to_string()),
            (_, _, End::Given) => ("soft", "given, not measured here".to_string()),
        };
        let took = call.ms.map_or("not measured".to_string(), |ms| format!("{} ms", number(ms)));
        let _ = writeln!(
            text,
            "<tr><td>{} {clock}</td><td data-label=\"Way\">{}</td><td data-label=\"Before\">{}</td>\
             <td data-label=\"After\">{}</td><td data-label=\"Result\"><span class=\"{class}\">{result}</span></td>\
             <td data-label=\"Took\">{took}</td></tr>",
            &day[5..],
            escaped(&call.way),
            size(call.before),
            size(call.after),
        );
    }
    *text += "</tbody></table></div>\n";
}

fn bytes(n: u64) -> String {
    format!("{} B", number(n))
}

/// A number with a comma after each three digits.
pub fn number(n: u64) -> String {
    let digits = n.to_string();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
