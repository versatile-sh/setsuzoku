//! The forms of `ls -l` and `git blame` for a run of lines between others.

use crate::parts::{END, Part};
use crate::{blamed, long};

type Turn = fn(&str) -> Result<String, String>;

/// Every run of lines that `is_one` knows and nobody has taken, when its short form has fewer bytes.
fn runs(lines: &[&str], taken: &[bool], is_one: impl Fn(&str) -> bool, shorten: Turn) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let from = at;
        while at < lines.len() && !taken[at] && is_one(lines[at]) {
            at += 1;
        }
        let text = lines[from..at].join("\n");
        if at - from > 1
            && let Ok(short) = shorten(&text)
            && short.len() < text.len()
        {
            parts.push(Part { lines: from..at, short: short.split('\n').map(String::from).collect() });
        }
        at = at.max(from + 1);
    }
    parts
}

pub fn long(lines: &[&str], taken: &[bool]) -> Vec<Part> {
    let is_total =
        |line: &str| line.strip_prefix("total ").is_some_and(|size| size.starts_with(|c: char| c.is_ascii_digit()));
    runs(lines, taken, |line| is_total(line) || long::is_long(line), long::shorten)
}

pub fn blame(lines: &[&str], taken: &[bool]) -> Vec<Part> {
    runs(lines, taken, |line| blamed::shorten(line).is_ok(), blamed::shorten)
}

/// A long list goes on to its end mark or to the end of the text.
pub fn long_back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    long::is_short(lines.first()?).then_some(())?;
    let count = lines.iter().position(|line| *line == END).unwrap_or(lines.len());
    turned(&lines[..count], long::back)
}

pub fn blame_back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let is_head = |line: &str| line.contains(" (") && blamed::back(&format!("{line}\n1:")).is_ok();
    let is_line =
        |line: &str| line.split_once(':').is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    is_head(lines.first()?).then_some(())?;
    let mut known: Vec<&str> = Vec::new();
    let mut count = 0;
    while let Some(line) = lines.get(count) {
        let is_next = lines.get(count + 1).is_some_and(|next| is_line(next));
        if is_next && is_head(line) {
            known.extend(line.split(' ').next());
        } else if !is_line(line) && !(is_next && known.contains(line)) {
            break;
        }
        count += 1;
    }
    turned(&lines[..count], blamed::back)
}

fn turned(lines: &[&str], back: Turn) -> Option<(usize, Vec<String>)> {
    let original = back(&lines.join("\n")).ok()?;
    Some((lines.len(), original.split('\n').map(String::from).collect()))
}
