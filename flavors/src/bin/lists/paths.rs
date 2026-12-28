//! A list of paths, as `find` prints it: names of one folder stand after its whole path.

use crate::words::{read, row, split, word};

pub fn shorten(text: &str) -> Result<String, String> {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in text.split('\n') {
        let (folder, name) = split(line);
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
    Ok(lines.join("\n"))
}

pub fn back(short: &str) -> Result<String, String> {
    let mut paths = Vec::new();
    for line in short.split('\n') {
        let words = read(line).ok_or("a line that is not made of names")?;
        let (folder, names) = match words.split_first() {
            Some((first, names)) if first.heads => (first.name, names),
            _ => ("", &words[..]),
        };
        paths.extend(names.iter().map(|word| format!("{folder}{}", word.name)));
    }
    Ok(paths.join("\n"))
}
