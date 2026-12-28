//! The short form: a mark for each file, and sign and line numbers once in front of each block of changed lines.

/// One piece of a change. Lines that did not change are no piece, so they are left out.
#[derive(Debug, PartialEq)]
pub enum Part {
    /// A commit, or a line of its message.
    Said(String),
    File(String),
    /// The function or section that git names beside a hunk, when it is another one than before.
    Place(String),
    Block {
        sign: char,
        number: usize,
        lines: Vec<String>,
    },
    /// `\ No newline at end of file`.
    Note(String),
}

const FILE: &str = "== ";
const PLACE: &str = "@ ";
pub const NOTE: &str = "\\ ";
pub const COMMIT: &str = "commit ";

/// The last line when the text would end in an empty one, because Claude Code cuts what is empty at the end.
const END: &str = "\\ End of the change";

/// So many letters of a commit id are kept.
pub const ID: usize = 10;

pub fn write(parts: &[Part]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            Part::Said(line) | Part::Note(line) => out += line,
            Part::File(name) => out += &format!("{FILE}{name}"),
            Part::Place(name) => out += &format!("{PLACE}{name}"),
            Part::Block { sign, number, lines } => {
                let last = match lines.len() {
                    0 | 1 => String::new(),
                    count => format!("-{}", number + count - 1),
                };
                out += &format!("{sign}{number}{last}:{}", lines.join("\n"));
            }
        }
        out.push('\n');
    }
    out
}

pub fn ended(short: String) -> String {
    let is_empty = |c: char| c.is_whitespace() || c == '\u{feff}';
    match short.strip_suffix('\n') {
        Some(lines) if lines.ends_with(is_empty) => format!("{short}{END}\n"),
        _ => short,
    }
}

/// Reads the short form again. Nothing when it is not one.
pub fn read(short: &str) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    let mut counts = Vec::new();
    let mut in_file = false;
    let lines = short.strip_suffix('\n')?;
    let lines = lines.strip_suffix(END).and_then(|before| before.strip_suffix('\n')).unwrap_or(lines);
    for line in lines.split('\n') {
        in_file &= !starts_commit(line);
        if let Some(name) = line.strip_prefix(FILE) {
            in_file = true;
            parts.push(Part::File(name.into()));
        } else if !in_file {
            parts.push(Part::Said(line.into()));
        } else if let Some(name) = line.strip_prefix(PLACE) {
            parts.push(Part::Place(name.into()));
        } else if line.starts_with(NOTE) {
            parts.push(Part::Note(line.into()));
        } else if let Some((sign, number, count, text)) = starts_block(line) {
            counts.push(count);
            parts.push(Part::Block { sign, number, lines: vec![text.into()] });
        } else {
            let Some(Part::Block { lines, .. }) = parts.last_mut() else { return None };
            lines.push(line.into());
        }
    }
    let held = parts.iter().filter_map(|part| match part {
        Part::Block { lines, .. } => Some(lines.len()),
        _ => None,
    });
    held.eq(counts).then_some(parts)
}

fn starts_commit(line: &str) -> bool {
    let id = line.strip_prefix(COMMIT).and_then(|rest| rest.split(' ').next());
    id.is_some_and(|id| id.len() == ID && id.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Sign, first line, how many lines the head says, and the text of the first one.
fn starts_block(line: &str) -> Option<(char, usize, usize, &str)> {
    let sign = line.chars().next().filter(|c| matches!(c, '+' | '-'))?;
    let (numbers, text) = line[1..].split_once(':')?;
    let (first, last) = numbers.split_once('-').map_or((numbers, None), |(first, last)| (first, Some(last)));
    let number = |digits: &str| digits.parse::<usize>().ok().filter(|_| digits.bytes().all(|b| b.is_ascii_digit()));
    let first = number(first)?;
    let count = match last {
        Some(last) => number(last)?.checked_sub(first).filter(|more| *more > 0)?.checked_add(1)?,
        None => 1,
    };
    Some((sign, first, count, text))
}
