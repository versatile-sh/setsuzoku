//! What `ls` prints: the names of a folder beside each other, and with `-R` each folder before its names.

use crate::words::{below, heading, read, row, word};
use crate::{long, paths};

const HERE: &str = ".";

pub fn shorten(text: &str) -> Result<String, String> {
    if long::is_long(text) {
        return long::shorten(text);
    }
    if !text.lines().next().is_some_and(|first| first.ends_with(':')) {
        return row(&text.split('\n').collect::<Vec<_>>());
    }
    let mut folders: Vec<(&str, Vec<&str>)> = Vec::new();
    for part in text.split("\n\n") {
        let mut lines = part.split('\n');
        let folder = lines.next().and_then(|line| line.strip_suffix(':')).ok_or("a part without its folder")?;
        folders.push((folder, lines.collect()));
    }
    let root = folders[0].0;
    let is_below = |(folder, _): &(&str, _)| folder.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'));
    let root = if folders.len() > 1 && folders[1..].iter().all(is_below) { root } else { "" };
    let mut lines = Vec::new();
    for (folder, names) in folders {
        let folder = match folder.strip_prefix(root) {
            Some("") => HERE,
            Some(rest) if !root.is_empty() => &rest[1..],
            _ => folder,
        };
        let gap = if names.is_empty() { "" } else { " " };
        lines.push(format!("{}:{gap}{}", word(folder)?, row(&names)?));
    }
    Ok(heading(root)? + &lines.join("\n"))
}

pub fn back(short: &str) -> Result<String, String> {
    if long::is_short(short) {
        return long::back(short);
    }
    let (root, lines) = below(short);
    let mut parts = Vec::new();
    for line in lines.split('\n') {
        let words = read(line).ok_or("a line that is not made of names")?;
        let (first, names) = words.split_first().ok_or("a line without a name")?;
        if !first.heads {
            return paths::back(short);
        }
        let mut part = match first.name {
            name if root.is_empty() => format!("{name}:"),
            HERE => format!("{root}:"),
            name => format!("{root}/{name}:"),
        };
        names.iter().for_each(|word| part.push_str(&format!("\n{}", word.name)));
        parts.push(part);
    }
    Ok(parts.join("\n\n"))
}
