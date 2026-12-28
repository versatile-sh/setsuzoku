//! The one page about the ledger: a single file with its own style, which loads nothing and renews itself.

use crate::ledger::{self, Call, End, Ledger, Sum};
use crate::store::Store;
use crate::table::{Switch, Table};
use crate::text::{NAME, Result, write_whole};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

const BYTES_TO_A_TOKEN: u64 = 4;
const LAST: usize = 20;

const STYLE: &str = "\
:root{color-scheme:light dark;--back:#fff;--text:#17151a;--soft:#6d6873;--line:#ece8ee;--pink:#d6246e;\
--green:#137a3d;--yellow:#8a6100;--red:#c62828;--red-back:#fdeceb;--yellow-back:#fdf5df}\
@media (prefers-color-scheme:dark){:root{--back:#121114;--text:#f2eff4;--soft:#a39dab;--line:#2b282f;--pink:#ff5c9d;\
--green:#57cf85;--yellow:#e8bb4a;--red:#ff7a72;--red-back:#361a1a;--yellow-back:#322812}}\
body{margin:0 auto;max-width:64rem;padding:1.25rem;background:var(--back);color:var(--text);\
font:15px/1.5 system-ui,sans-serif}\
h1{font-size:1rem;margin:0;color:var(--pink)}h2{font-size:1rem;margin:2rem 0 .5rem}\
p{margin:.25rem 0}.soft,small{color:var(--soft)}\
.big{font-size:clamp(2.25rem,11vw,4rem);font-weight:700;line-height:1.1;margin:.75rem 0 0;color:var(--pink)}\
table{width:100%;border-collapse:collapse}th,td{text-align:right;padding:.4rem .5rem;border-bottom:1px solid var(--line);\
font-variant-numeric:tabular-nums}th{color:var(--soft);font-weight:500;font-size:.85rem}\
th:first-child,td:first-child{text-align:left;overflow-wrap:anywhere}\
.last th:nth-child(2),.last td:nth-child(2){text-align:left}\
.good{color:var(--green)}.warn{color:var(--yellow)}.bad{color:var(--red)}\
tr.warn-row{background:var(--yellow-back)}tr.bad-row{background:var(--red-back)}\
tr.warn-row td,tr.bad-row td{color:var(--text)}tr.warn-row .warn,tr.warn-row .good{color:var(--yellow)}\
tr.bad-row .bad{color:var(--red)}tr.warn-row .good{color:var(--green)}tr.bad-row .good{color:var(--green)}\
@media (max-width:600px){thead{display:none}table,tbody,tr,td{display:block}\
.last td:nth-child(2){text-align:right}tr{border:1px solid var(--line);border-radius:.5rem;margin:.5rem 0;padding:.35rem .6rem}\
td{display:flex;justify-content:space-between;gap:1rem;border:0;padding:.1rem 0;text-align:right}\
td::before{content:attr(data-label);color:var(--soft);text-align:left}\
td:first-child{display:block;font-weight:600}td:first-child::before{content:none}}";

/// Writes the page in one step and says where it is.
pub fn write(store: &Store) -> Result<PathBuf> {
    let place = store.root.join("page.html");
    let table = store.state().ok().and_then(|state| store.table_to_replace(&state));
    let text = page(&ledger::read(&store.root), table.as_ref(), ledger::now(), ledger::is_off(store));
    write_whole(&place, text.as_bytes())?;
    Ok(place)
}

fn page(kept: &Ledger, table: Option<&Table>, now: u64, off: bool) -> String {
    let (today, clock) = ledger::day_and_clock(now);
    let mut ways: BTreeMap<&str, Sum> = BTreeMap::new();
    for ((_, way), sum) in &kept.days {
        ways.entry(way).or_default().join(sum);
    }
    for call in &kept.calls {
        ways.entry(&call.way).or_default().add(call);
    }
    let mut of_today = Sum::default();
    for (_, sum) in kept.days.iter().filter(|((day, _), _)| *day == today) {
        of_today.join(sum);
    }
    for call in kept.calls.iter().filter(|call| ledger::day_and_clock(call.time).0 == today) {
        of_today.add(call);
    }
    let mut all = Sum::default();
    for sum in ways.values() {
        all.join(sum);
    }

    let mut text = format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
         <meta http-equiv=\"refresh\" content=\"3\">\n<title>{NAME}: what got shorter</title>\n\
         <style>{STYLE}</style></head><body>\n<h1>{NAME}</h1>\n\
         <p class=\"soft\">Counted on this computer, never sent anywhere. Written {today} {clock}.</p>\n"
    );
    if off {
        let _ = writeln!(text, "<p class=\"warn\">The ledger is off: new calls are not counted.</p>");
    }
    if all.calls() == 0 {
        text += "<p>Nothing was counted yet.</p>\n</body></html>\n";
        return text;
    }
    let _ = writeln!(
        text,
        "<p class=\"big {}\">{} bytes</p>\n<p>made shorter today ({today})</p>\n\
         <p><strong>{} bytes in all</strong>, from {} to {} bytes.</p>\n\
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
    text += "</body></html>\n";
    text
}

/// Bytes that are less to read. A minus says that there is more to read.
fn saved(sum: &Sum) -> String {
    match sum.before.checked_sub(sum.after) {
        Some(less) => number(less),
        None => format!("-{}", number(sum.after - sum.before)),
    }
}

fn ways_of(text: &mut String, ways: &BTreeMap<&str, Sum>) {
    *text += "<h2>Each way</h2>\n<table><thead><tr><th>Way</th><th>Calls</th><th>Before</th><th>After</th>\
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
    *text += "</tbody></table>\n";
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
            "<h2>In whole jobs our tests measured</h2>\n<p class=\"soft\">From the table in use, not from the calls \
             on this computer.{invented}</p>\n{rows}"
        );
    }
}

fn last(text: &mut String, calls: &[Call]) {
    if calls.is_empty() {
        return;
    }
    *text += "<h2>Last calls</h2>\n<table class=\"last\"><thead><tr><th>When</th><th>Way</th><th>Before</th><th>After</th>\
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
    *text += "</tbody></table>\n";
}

fn bytes(n: u64) -> String {
    format!("{} B", number(n))
}

/// A number with a comma after each three digits.
fn number(n: u64) -> String {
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

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
