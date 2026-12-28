//! A text in which some runs of lines have a short form and all other lines stay as they are.

use std::ops::Range;

/// Reads one short part at the start of the lines: how many lines it has, and the lines that it stands for.
pub type Back = fn(&[&str]) -> Option<(usize, Vec<String>)>;

/// Lines of the original, and what stands in their place.
pub struct Part {
    pub lines: Range<usize>,
    pub short: Vec<String>,
}

/// Closes a part when the line after it could be read as one more line of it.
pub const END: &str = "==";

/// So many lines after a part are looked at, to tell whether they could belong to it.
const AHEAD: usize = 8;

/// Puts the parts into the text and reads the result back. A part that does not come back stays as it was.
pub fn write(text: &str, mut parts: Vec<Part>, backs: &[Back]) -> Result<String, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    loop {
        if parts.is_empty() {
            return Err("nothing in it has a shorter form".into());
        }
        let short = join(&lines, &parts, backs);
        let again = read(&short, backs);
        if again == text {
            return if short.len() < text.len() { Ok(short) } else { Err("it would not get shorter".into()) };
        }
        let wrong = again.split('\n').zip(&lines).take_while(|(have, want)| have == *want).count();
        let near = parts.iter().rposition(|part| part.lines.start <= wrong);
        parts.remove(near.ok_or("a line of it looks like a short form")?);
    }
}

/// The original of a text that `write` made.
pub fn read(short: &str, backs: &[Back]) -> String {
    let lines: Vec<&str> = short.split('\n').collect();
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        match backs.iter().find_map(|back| back(&lines[at..])) {
            Some((count, original)) => {
                out.extend(original);
                at += count;
                at += usize::from(lines.get(at) == Some(&END));
            }
            None => {
                out.push(lines[at].into());
                at += 1;
            }
        }
    }
    out.join("\n")
}

fn join(lines: &[&str], parts: &[Part], backs: &[Back]) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut end = lines.len();
    for part in parts.iter().rev() {
        out.extend(lines[part.lines.end..end].iter().rev());
        end = part.lines.start;
        let next: Vec<&str> = out.iter().rev().take(AHEAD).copied().collect();
        if next.first() == Some(&END) || takes_more(&part.short, &next, backs) {
            out.push(END);
        }
        out.extend(part.short.iter().rev().map(String::as_str));
    }
    out.extend(lines[..end].iter().rev());
    out.reverse();
    out.join("\n")
}

/// Whether the last short form in `short` would also take lines of `next`.
fn takes_more(short: &[String], next: &[&str], backs: &[Back]) -> bool {
    let all: Vec<&str> = short.iter().map(String::as_str).chain(next.iter().copied()).collect();
    let mut at = 0;
    while at < short.len() {
        at += backs.iter().find_map(|back| back(&all[at..])).map_or(1, |(count, _)| count);
    }
    at > short.len()
}
