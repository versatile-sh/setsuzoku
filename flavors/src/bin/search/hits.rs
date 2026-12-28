//! What `grep`, `git grep` and `rg` print: each path once above its lines.

use crate::files::Files;
use crate::parts::Part;

const HEAD: &str = "== ";
/// What `grep` writes between two places that do not touch.
const GAP: &str = "--";
/// A group has to win at least so many bytes.
const LEAST: usize = 8;
/// A path ends in the first part of a line, so nobody looks further.
const FAR: usize = 400;
/// A line without a number has to say at least so much, or it could be anything.
const SAYS: usize = 4;
/// A line that `cut` ended has to be this long before its start is enough.
const CUT: usize = 20;

/// What is known about the command that printed the lines.
#[derive(Clone, Copy)]
pub struct Trust {
    /// Whether lines without a number can be found, too.
    pub bare: bool,
    /// Whether something cut the end of the lines.
    pub cut: bool,
}

struct Hit {
    path: usize,
    /// Where the short line begins: after the path, or after the sign that follows it.
    rest: usize,
    sure: bool,
}

/// Finds the groups. A line counts only when the file that it names holds this text, at this line when it has a number.
pub fn find(lines: &[&str], files: &mut Files, trust: Trust, taken: &[bool]) -> Vec<Part> {
    let mut last = "";
    let mut hits = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let hit = (!taken[at]).then(|| read(line, last, files, trust, at + 1 == lines.len())).flatten();
        if let Some(hit) = &hit {
            last = &line[..hit.path];
        }
        hits.push(hit);
    }
    let path = |at: usize| hits.get(at).and_then(|hit: &Option<Hit>| hit.as_ref()).map(|hit| &lines[at][..hit.path]);
    let mut parts = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let Some(name) = path(at).filter(|_| hits[at].as_ref().is_some_and(|hit| hit.sure)) else {
            at += 1;
            continue;
        };
        let from = at;
        let mut short = vec![format!("{HEAD}{name}")];
        let mut won = 0;
        while at < lines.len() {
            if path(at) == Some(name) {
                let rest = hits[at].as_ref().map_or(0, |hit| hit.rest);
                short.push(lines[at][rest..].into());
                won += rest;
            } else if lines[at] == GAP && path(at + 1) == Some(name) {
                short.push(GAP.into());
            } else {
                break;
            }
            at += 1;
        }
        if at - from > 1 && won >= short[0].len() + 1 + LEAST {
            parts.push(Part { lines: from..at, short });
        }
    }
    parts
}

fn read(line: &str, last: &str, files: &mut Files, trust: Trust, is_end: bool) -> Option<Hit> {
    let signs = line.bytes().enumerate().take(FAR).filter(|(at, b)| *at > 0 && matches!(b, b':' | b'-'));
    let same = line.strip_prefix(last).filter(|rest| !last.is_empty() && rest.starts_with([':', '-']));
    let mut ends: Vec<usize> = same.map(|_| last.len()).into_iter().chain(signs.map(|(at, _)| at)).collect();
    ends.dedup();
    ends.into_iter().find_map(|path| {
        let text = files.read(&line[..path])?;
        let (sign, rest) = line[path..].split_at(1);
        if let Some((number, said)) = numbered(rest).filter(|(number, _)| rest[*number..].starts_with(sign)) {
            let said = said.trim_end();
            let is_it = |have: &str| have == said || trust.cut && said.len() >= CUT && have.starts_with(said);
            if text.has_at(rest[..number].parse().ok()?, is_it) {
                return Some(Hit { path, rest: path + 1, sure: true });
            }
        }
        let known = trust.bare && text.has(rest) && (!is_end || !rest.is_empty());
        known.then(|| Hit { path, rest: path, sure: rest.trim().len() >= SAYS })
    })
}

/// The digits at the start and what follows the sign after them.
fn numbered(line: &str) -> Option<(usize, &str)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = line[digits..].strip_prefix([':', '-'])?;
    (digits > 0).then_some((digits, rest))
}

/// Reads one group: its path, and the lines below it that begin with a number or a sign.
pub fn back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let path = lines.first()?.strip_prefix(HEAD).filter(|path| !path.is_empty())?;
    let full = |line: &str| {
        if line == GAP {
            return None;
        }
        if let Some((digits, _)) = numbered(line) {
            return Some(format!("{path}{}{line}", &line[digits..=digits]));
        }
        line.starts_with([':', '-']).then(|| format!("{path}{line}"))
    };
    let mut out = Vec::new();
    let mut at = 1;
    while let Some(line) = lines.get(at) {
        match full(line) {
            Some(whole) => out.push(whole),
            None if *line == GAP && lines.get(at + 1).is_some_and(|next| full(next).is_some()) => out.push(GAP.into()),
            None => break,
        }
        at += 1;
    }
    (!out.is_empty()).then_some((at, out))
}
