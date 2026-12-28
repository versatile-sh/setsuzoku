//! Shortens a text that a person is about to hand over. In every doubt the text comes back as it was, byte for byte.

use crate::plan::{self, Kind, Way};
use crate::store::{Status, Store};
use crate::text::{NAME, Result};
use crate::{clipboard, run};
use std::io::Read;

const USAGE: &str = "write it like this: paste [FILE | --clipboard] [--as html|json|js|ts|text]";

/// What was asked: the place of the text, and what the person says that it is.
#[derive(Default)]
struct Wish<'a> {
    file: Option<&'a str>,
    clipboard: bool,
    kind: Option<Said>,
}

/// What a text is. TypeScript has a name of its own, because no test measured it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Known(Kind),
    TypeScript,
}

/// Answers a person: the text on the standard output, one line about it on the standard error.
pub fn person(words: &[&str]) -> u8 {
    match wish(words).and_then(|wish| answer(&wish)) {
        Ok(about) => {
            run::write_all(2, format!("{NAME}: {about}\n").as_bytes());
            0
        }
        Err(why) => {
            run::write_all(2, format!("{NAME}: {why}\n").as_bytes());
            1
        }
    }
}

fn wish<'a>(words: &[&'a str]) -> Result<Wish<'a>> {
    let mut wish = Wish::default();
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match *word {
            "--clipboard" => wish.clipboard = true,
            "--as" => wish.kind = Some(words.next().and_then(|name| named(name)).ok_or(USAGE)?),
            option if option.starts_with("--") => return Err(USAGE.into()),
            file if wish.file.is_none() => wish.file = Some(file),
            _ => return Err(USAGE.into()),
        }
    }
    if wish.clipboard && wish.file.is_some() { Err(USAGE.into()) } else { Ok(wish) }
}

fn answer(wish: &Wish) -> Result<String> {
    if wish.clipboard {
        let board = clipboard::Clipboard::find()?;
        let text = board.read()?;
        let (shorter, about) = shorten(&text, wish);
        if let Some(shorter) = shorter {
            board.replace(&text, &shorter)?;
        }
        return Ok(about);
    }
    let mut text = Vec::new();
    match wish.file {
        Some(file) if file != "-" => text = std::fs::read(file).map_err(|e| format!("cannot read {file}: {e}"))?,
        _ if run::is_terminal(0) => return Err(USAGE.into()),
        _ => drop(std::io::stdin().read_to_end(&mut text).map_err(|e| format!("cannot read the text: {e}"))?),
    }
    let (shorter, about) = shorten(&text, wish);
    run::write_all(1, shorter.as_ref().unwrap_or(&text));
    Ok(about)
}

/// The shorter text, if there is one, and the sentence for the person.
fn shorten(text: &[u8], wish: &Wish) -> (Option<Vec<u8>>, String) {
    let same = |why: &str| (None, format!("unchanged: {why}"));
    let Some(said) = wish.kind.or_else(|| of_name(wish.file?)).or_else(|| of_content(text)) else {
        return same(
            "this text is not plainly HTML or JSON. If it is JavaScript, add --as js, and for a log --as text",
        );
    };
    let Said::Known(kind) = said else { return same("no test measured TypeScript that is handed over") };
    let name = kind_name(kind);
    let ways = Store::open().and_then(|store| if store.is_off() { Ok(Vec::new()) } else { ways(&store, kind) });
    let ways = match ways {
        Ok(ways) => ways,
        Err(why) => return same(&why),
    };
    let takes = |s: &&Status| s.function.as_ref().is_some_and(|f| plan::fits(f, text));
    let mut on: Vec<&Status> = ways.iter().filter(|s| s.on).collect();
    on.sort_by_key(|s| ways.iter().any(|better| better.on && better.over.contains(&s.id)));
    let Some(way) = on.iter().find(|s| takes(s)).or(on.first()).copied() else {
        return same(&match ways.iter().find(|s| s.asks()) {
            Some(s) => waits(name, s, ways.iter().filter(|s| s.asks()).count()),
            None if ways.is_empty() => format!("this is {name}, and no way for it is installed, or everything is off"),
            None => format!("this is {name}, and no way for it is on. `{NAME} list` says why"),
        });
    };
    let Some(function) = way.function.as_ref() else { return same("the tool cannot run") };
    if !plan::is_kind(kind, text) {
        return same(&format!("this is no whole and valid {name}"));
    }
    if !plan::fits(function, text) {
        let (_, least, most) = function.output.unwrap_or((kind, 0, 0));
        return same(&format!("it has {} bytes, and {} was measured with {least} to {most}", text.len(), way.id));
    }
    let Some(shorter) = run::handed_over(function, text) else {
        return same(&format!("{} failed or gave nothing shorter", way.id));
    };
    let saved = 100.0 * (text.len() - shorter.len()) as f64 / text.len() as f64;
    let left = match &way.offer {
        Some(offer) => format!("In our tests of this way {}", offer.loss),
        None => "Our tests: nothing of the text is lost".into(),
    };
    let about =
        format!("{name}, by {}: {saved:.0}% shorter, {} to {} bytes. {left}.", way.id, text.len(), shorter.len());
    (Some(shorter), about)
}

fn waits(name: &str, way: &Status, others: usize) -> String {
    let start = format!("this is {name}, and {} waits for your yes", way.id);
    match &way.offer {
        Some(offer) if others == 1 => {
            let [total, typical] = offer.change.in_words();
            format!(
                "{start}. Whole jobs cost {total} with it, a typical one {typical}, and in our tests {}. If you want it: {}",
                offer.loss,
                offer.yes(&way.id)
            )
        }
        _ => format!("{start}, and it is not the only one. See: {NAME} waiting"),
    }
}

fn ways(store: &Store, kind: Kind) -> Result<Vec<Status>> {
    let all = store.status(&store.state()?)?;
    let fits = |s: &Status| {
        s.function.as_ref().is_some_and(|f| f.way == Way::Paste && f.output.is_some_and(|(have, ..)| have == kind))
    };
    Ok(all.into_iter().filter(fits).collect())
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Html => "HTML",
        Kind::Json => "JSON",
        Kind::JavaScript => "JavaScript",
        Kind::Text => "text",
    }
}

fn named(name: &str) -> Option<Said> {
    match name.to_ascii_lowercase().as_str() {
        "html" | "htm" => Some(Said::Known(Kind::Html)),
        "json" => Some(Said::Known(Kind::Json)),
        "text" | "txt" | "log" => Some(Said::Known(Kind::Text)),
        "js" | "mjs" | "cjs" | "javascript" => Some(Said::Known(Kind::JavaScript)),
        "ts" | "mts" | "cts" | "tsx" | "typescript" => Some(Said::TypeScript),
        _ => None,
    }
}

fn of_name(file: &str) -> Option<Said> {
    std::path::Path::new(file).extension()?.to_str().and_then(named)
}

/// Only what nobody can mistake: a page that says so in its first words, or JSON that can be read to its end.
fn of_content(text: &[u8]) -> Option<Said> {
    [Kind::Html, Kind::Json].into_iter().find(|kind| plan::is_kind(*kind, text)).map(Said::Known)
}
