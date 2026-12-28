//! What the lists share: names beside each other in one line, and the folder that all of them have.

/// A name in a line. `heads` says that a colon follows it, so it is the folder of the names after it.
#[derive(Clone, Copy)]
pub struct Word<'a> {
    pub name: &'a str,
    pub heads: bool,
}

/// A name as it stands in a line: in quotes when a space or a colon at its end could mislead.
pub fn word(name: &str) -> Result<String, String> {
    if name.contains(|c: char| c == '"' || c.is_control()) {
        return Err(format!("not a plain name: {name:?}"));
    }
    let misleads = name.is_empty() || name.ends_with(':') || name.contains(char::is_whitespace);
    Ok(if misleads { format!("\"{name}\"") } else { name.into() })
}

/// Names beside each other.
pub fn row(names: &[&str]) -> Result<String, String> {
    Ok(names.iter().map(|name| word(name)).collect::<Result<Vec<_>, _>>()?.join(" "))
}

/// All names of a line that `word` and `row` wrote.
pub fn read(line: &str) -> Option<Vec<Word<'_>>> {
    let mut all = Vec::new();
    let mut rest = line;
    loop {
        let (name, after) = match rest.strip_prefix('"') {
            Some(quoted) => quoted.split_once('"')?,
            None => {
                let end = rest.find(' ').unwrap_or(rest.len());
                rest.split_at(end - usize::from(rest[..end].ends_with(':')))
            }
        };
        let end = after.strip_prefix(':');
        all.push(Word { name, heads: end.is_some() });
        match end.unwrap_or(after) {
            "" => return Some(all),
            more => rest = more.strip_prefix(' ')?,
        }
    }
}

/// The folder and the name of a path. The folder keeps its last slash.
pub fn split(path: &str) -> (&str, &str) {
    path.split_at(path.rfind('/').map_or(0, |at| at + 1))
}

/// The longest folder that all these paths begin with, with its last slash, or nothing.
pub fn shared<'a>(mut paths: impl Iterator<Item = &'a str>) -> &'a str {
    let Some(first) = paths.next() else { return "" };
    let mut most = split(first).0;
    for path in paths {
        let same = most.bytes().zip(path.bytes()).take_while(|(a, b)| a == b).count();
        most = split(most.get(..same).unwrap_or("")).0;
    }
    most
}

/// The first line `in FOLDER:`, when there is a folder.
pub fn heading(root: &str) -> Result<String, String> {
    Ok(if root.is_empty() { String::new() } else { format!("in {}:\n", word(root)?) })
}

/// The folder of the first line, and the lines below it.
pub fn below(short: &str) -> (&str, &str) {
    let (first, rest) = short.split_once('\n').unwrap_or((short, ""));
    match read(first).as_deref() {
        Some([Word { name: "in", heads: false }, Word { name, heads: true }]) => (name, rest),
        _ => ("", short),
    }
}
