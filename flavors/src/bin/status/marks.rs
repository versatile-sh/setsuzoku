//! What `git status --short` prints: files of one folder with the same two letters stand after both.

use crate::folders;
use crate::parts::Part;

/// Two letters and a space.
const WIDE: usize = 3;

pub fn find(lines: &[&str], is_path: impl Fn(&str) -> bool) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let from = at;
        let mark = mark(lines[at]);
        while mark.is_some() && lines.get(at).is_some_and(|line| self::mark(line) == mark) {
            at += 1;
        }
        let Some(mark) = mark else {
            at += 1;
            continue;
        };
        let paths: Vec<&str> = lines[from..at].iter().map(|line| &line[WIDE..]).collect();
        for mut part in folders::find(&paths, |path| mark.contains('D') || is_path(path)) {
            part.lines = part.lines.start + from..part.lines.end + from;
            part.short[0].insert_str(0, mark);
            parts.push(part);
        }
    }
    parts
}

fn mark(line: &str) -> Option<&str> {
    let mark = line.get(..WIDE).filter(|mark| *mark != "   ")?;
    let is_mark = mark.ends_with(' ') && mark[..WIDE - 1].bytes().all(|b| b" MADTU?!".contains(&b));
    is_mark.then_some(mark)
}

/// Reads one line that `find` wrote.
pub fn back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let line = lines.first()?;
    let mark = mark(line)?;
    let (count, paths) = folders::back(&[&line[WIDE..]])?;
    Some((count, paths.iter().map(|path| format!("{mark}{path}")).collect()))
}
