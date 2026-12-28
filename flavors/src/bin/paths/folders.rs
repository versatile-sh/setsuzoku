//! A list of paths, one in a line: names that follow each other in one folder stand after its whole path.

use crate::parts::Part;
use crate::words::{read, row, split, word};

/// Stands before names without a folder, as in the headings of `ls -R`. It costs three letters, so a few are not enough.
const HERE: &str = ".";
const FEW: usize = 3;

pub fn find(lines: &[&str], is_path: impl Fn(&str) -> bool) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let from = at;
        let (folder, _) = split(lines[at]);
        let mut names = Vec::new();
        while let Some((_, name)) = lines.get(at).map(|line| split(line)).filter(|(own, _)| *own == folder) {
            if name.is_empty() || !is_path(lines[at]) {
                break;
            }
            names.push(name);
            at += 1;
        }
        if is_enough(folder, &names)
            && let Ok(line) = line(folder, &names)
        {
            parts.push(Part { lines: from..at, short: vec![line] });
        }
        at = at.max(from + 1);
    }
    parts
}

fn is_enough(folder: &str, names: &[&str]) -> bool {
    names.len() > if folder.is_empty() { FEW } else { 1 }
}

fn line(folder: &str, names: &[&str]) -> Result<String, String> {
    let folder = if folder.is_empty() { HERE.into() } else { word(folder)? };
    Ok(format!("{folder}: {}", row(names)?))
}

/// Reads one line that `find` wrote.
pub fn back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let words = read(lines.first()?)?;
    let (first, rest) = words.split_first()?;
    let folder = if first.name == HERE { "" } else { first.name };
    let names: Vec<&str> = rest.iter().map(|word| word.name).collect();
    let is_folder = first.heads && (folder.is_empty() || folder.ends_with('/'));
    let is_plain = names.iter().all(|name| !name.contains('/')) && is_enough(folder, &names);
    let is_ours = is_folder && is_plain && line(folder, &names).is_ok_and(|line| line == lines[0]);
    is_ours.then(|| (1, names.iter().map(|name| format!("{folder}{name}")).collect()))
}
