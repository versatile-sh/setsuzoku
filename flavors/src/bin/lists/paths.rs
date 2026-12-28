//! A list of paths, as `find` prints it: each folder once, with its names after it.

use crate::words::{below, heading, read, row, shared, split, word};

pub fn shorten(text: &str) -> Result<String, String> {
    let root = shared(text.split('\n'));
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in text.split('\n') {
        let (folder, name) = split(&line[root.len()..]);
        match groups.last_mut().filter(|last| last.0 == folder) {
            Some(last) => last.1.push(name),
            None => groups.push((folder, vec![name])),
        }
    }
    let mut lines = Vec::new();
    for (folder, names) in groups {
        lines.push(match names[..] {
            [name] => word(&format!("{folder}{name}"))?,
            _ if folder.is_empty() => row(&names)?,
            _ => format!("{}: {}", word(folder)?, row(&names)?),
        });
    }
    Ok(heading(root)? + &lines.join("\n"))
}

pub fn back(short: &str) -> Result<String, String> {
    let (root, lines) = below(short);
    let mut paths = Vec::new();
    for line in lines.split('\n') {
        let words = read(line).ok_or("a line that is not made of names")?;
        let (folder, names) = match words.split_first() {
            Some((first, names)) if first.heads => (first.name, names),
            _ => ("", &words[..]),
        };
        paths.extend(names.iter().map(|word| format!("{root}{folder}{}", word.name)));
    }
    Ok(paths.join("\n"))
}
