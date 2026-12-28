//! What the ledger says, in a few lines for the terminal.

use crate::ledger::{self, BYTES_TO_A_TOKEN, End, Ledger, Sum};
use crate::report::number;
use crate::store::Store;
use crate::text::NAME;
use serde_json::{Value, json};

/// What the lines say, whatever their form.
struct Gain {
    today: Sum,
    all: Sum,
    best: Option<(String, Sum)>,
    /// The way whose original was given most often, or whose text was longer.
    no_help: Option<(String, Sum)>,
}

fn gain(kept: &Ledger, now: u64) -> Gain {
    let ways = kept.ways();
    let mut all = Sum::default();
    ways.values().for_each(|sum| all.join(sum));
    let named = |found: Option<(&&str, &Sum)>| found.map(|(way, sum)| ((*way).to_string(), *sum));
    let less = |sum: &Sum| sum.before.saturating_sub(sum.after);
    let more = |sum: &Sum| sum.after.saturating_sub(sum.before);
    Gain {
        today: kept.of_day(&ledger::day_and_clock(now).0),
        best: named(ways.iter().filter(|(_, sum)| less(sum) > 0).max_by_key(|(_, sum)| less(sum))),
        no_help: named(
            ways.iter()
                .filter(|(_, sum)| not_helped(sum) > 0 || more(sum) > 0)
                .max_by_key(|(_, sum)| (more(sum), not_helped(sum))),
        ),
        all,
    }
}

fn not_helped(sum: &Sum) -> u64 {
    sum.of(End::Same) + sum.of(End::Failed)
}

fn counted(sum: &Sum) -> u64 {
    sum.calls() - sum.of(End::Given)
}

/// How far two sizes are apart, and the word for it.
fn apart(sum: &Sum) -> (u64, &'static str) {
    (sum.before.abs_diff(sum.after), if sum.after > sum.before { "more" } else { "less" })
}

fn percent(sum: &Sum) -> f64 {
    if sum.before == 0 { 0.0 } else { 100.0 * apart(sum).0 as f64 / sum.before as f64 }
}

fn row(name: &str, sum: &Sum) -> String {
    if counted(sum) == 0 {
        return format!("{name:<10}nothing was counted\n");
    }
    let (bytes, word) = apart(sum);
    format!(
        "{name:<10}{} of {} calls got shorter: {} to {} bytes, {:.0}% {word}, about {} tokens {word}\n",
        number(sum.of(End::Shorter)),
        number(counted(sum)),
        number(sum.before),
        number(sum.after),
        percent(sum),
        number(bytes / BYTES_TO_A_TOKEN),
    )
}

/// Today and all time, the best way and the one that did not help.
pub fn lines(store: &Store) -> String {
    let gain = gain(&ledger::read(&store.root), ledger::now());
    let off = if ledger::is_off(store) { "The ledger is off, so new calls are not counted.\n" } else { "" };
    if gain.all.calls() == 0 {
        return if off.is_empty() { "Nothing was counted yet.\n".into() } else { off.into() };
    }
    let mut text = row("Today", &gain.today) + &row("All time", &gain.all);
    if let Some((way, sum)) = &gain.best {
        text += &format!("{:<10}{way}, {} bytes less in all\n", "Best", number(apart(sum).0));
    }
    if let Some((way, sum)) = &gain.no_help {
        let (bytes, word) = apart(sum);
        text += &format!("{:<10}{way}, ", "No help");
        text += &match word {
            "more" => format!("{} bytes more in all\n", number(bytes)),
            _ => format!("the original was given in {} of {} calls\n", number(not_helped(sum)), number(sum.calls())),
        };
    }
    if gain.all.of(End::Given) > 0 {
        let given = number(gain.all.of(End::Given));
        text += &format!(
            "{:<10}{given} of {} calls, because the size of the original is not known\n",
            "Left out",
            number(gain.all.calls())
        );
    }
    text + off + &format!("Tokens are an estimate, {BYTES_TO_A_TOKEN} bytes to a token. More: {NAME} page\n")
}

/// The same numbers for programs.
pub fn json(store: &Store) -> String {
    let gain = gain(&ledger::read(&store.root), ledger::now());
    let less = |sum: &Sum| sum.before as i64 - sum.after as i64;
    let sums = |sum: &Sum| {
        json!({
            "calls": counted(sum),
            "shorter": sum.of(End::Shorter),
            "original_given": not_helped(sum),
            "size_not_known": sum.of(End::Given),
            "bytes_before": sum.before,
            "bytes_after": sum.after,
            "tokens_less_estimate": less(sum) / BYTES_TO_A_TOKEN as i64,
        })
    };
    let way = |found: &Option<(String, Sum)>| {
        found.as_ref().map_or(Value::Null, |(name, sum)| {
            let mut all = sums(sum);
            all["way"] = name.as_str().into();
            all
        })
    };
    let all = json!({
        "today": sums(&gain.today),
        "all_time": sums(&gain.all),
        "best": way(&gain.best),
        "no_help": way(&gain.no_help),
        "bytes_to_a_token": BYTES_TO_A_TOKEN,
        "ledger_is_on": !ledger::is_off(store),
    });
    format!("{all}\n")
}

/// Today in a few words, or nothing when there is nothing to say.
pub fn line(store: &Store) -> String {
    let today = ledger::read(&store.root).of_day(&ledger::day_and_clock(ledger::now()).0);
    if counted(&today) == 0 {
        return String::new();
    }
    let (_, word) = apart(&today);
    let calls = if counted(&today) == 1 { "call" } else { "calls" };
    format!("{NAME}: {:.0}% {word} to read in {} {calls} today\n", percent(&today), number(counted(&today)))
}
