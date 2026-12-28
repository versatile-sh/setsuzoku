//! What `git log` and `git show` print about a commit: its id, author and date in one line, and its message below.

use crate::parts::Part;

const COMMIT: &str = "commit ";
/// So many letters has an id.
const ID: usize = 40;
const MERGE: &str = "Merge: ";
const AUTHOR: &str = "Author: ";
const DATE: &str = "Date:   ";
/// Git puts so much in front of each line of a message. One space is left of it.
const INDENT: &str = "    ";

/// An author and the address that was said with the name before.
type Known = Vec<(String, String)>;

/// Commits that follow each other are one part.
pub fn find(lines: &[&str]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let mut known = Known::new();
    let mut at = 0;
    while at < lines.len() {
        let follows = parts.last().is_some_and(|part| part.lines.end + 1 == at && lines[at - 1].is_empty());
        if !follows && !lines[at].is_empty() {
            known.clear();
        }
        match one(&lines[at..], &mut known) {
            Some((count, short)) => {
                match parts.last_mut().filter(|_| follows) {
                    Some(part) => {
                        part.lines.end = at + count;
                        part.short.extend(short);
                    }
                    None => parts.push(Part { lines: at..at + count, short }),
                }
                at += count;
            }
            None => at += 1,
        }
    }
    parts
}

fn is_id(word: &str) -> bool {
    word.len() == ID && word.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Where the id ends, with the names of branches and tags behind it.
fn head(line: &str) -> Option<usize> {
    let (id, rest) = line.strip_prefix(COMMIT)?.split_at_checked(ID)?;
    let names = if rest.starts_with(" (") { rest.find(')')? + 1 } else { 0 };
    is_id(id).then_some(COMMIT.len() + ID + names)
}

/// One commit at the start of the lines: how many lines it has, and its short lines.
fn one(lines: &[&str], known: &mut Known) -> Option<(usize, Vec<String>)> {
    (head(lines[0])? == lines[0].len()).then_some(())?;
    let mut at = 1;
    let merge = lines.get(at).filter(|line| line.starts_with(MERGE));
    at += usize::from(merge.is_some());
    let who = lines.get(at)?.strip_prefix(AUTHOR)?;
    let date = lines.get(at + 1)?.strip_prefix(DATE)?;
    let (name, mail) = who.split_at(who.rfind(" <").filter(|_| who.ends_with('>'))?);
    at += 2;
    let said = if known.iter().any(|(n, m)| n == name && m == mail) { name } else { who };
    let mut short = vec![format!("{}, {said}, {date}", lines[0])];
    short.extend(merge.map(|line| line.to_string()));
    if !lines.get(at)?.is_empty() || !lines.get(at + 1)?.starts_with(INDENT) {
        return None;
    }
    at += 1;
    while let Some(said) = lines.get(at).and_then(|line| line.strip_prefix(INDENT)) {
        short.push(if said.is_empty() { String::new() } else { format!(" {said}") });
        at += 1;
    }
    if lines.get(at).is_some_and(|line| line.is_empty()) {
        let files: Vec<String> = lines[at + 1..].iter().map_while(|line| counted(line)).collect();
        let end = at + 1 + files.len();
        if let Some(sum) = lines.get(end).filter(|line| !files.is_empty() && is_sum(line)) {
            short.extend(files);
            short.push(sum.to_string());
            at = end + 1;
        }
    }
    let mut again = known.clone();
    let (count, original) = one_back(&short.iter().map(String::as_str).collect::<Vec<_>>(), &mut again)?;
    (count == short.len() && original.iter().eq(&lines[..at])).then(|| {
        *known = again;
        (at, short)
    })
}

/// A line of `--stat` without the space that only makes columns.
fn counted(line: &str) -> Option<String> {
    let (name, count) = line.strip_prefix(' ')?.rsplit_once(" | ")?;
    let is_count = count.trim_start().starts_with(|c: char| c.is_ascii_digit()) || count.starts_with("Bin ");
    (is_count && !name.starts_with(' ')).then(|| format!(" {} | {}", name.trim_end(), count.trim_start()))
}

fn is_sum(line: &str) -> bool {
    let words: Vec<&str> = line.split(' ').take(4).collect();
    matches!(words[..], ["", count, files, changed] if count.bytes().all(|b| b.is_ascii_digit())
        && files.starts_with("file") && changed.starts_with("changed"))
}

/// The columns that git makes for the files of one commit.
fn columns(files: &[&str]) -> Vec<String> {
    let split: Vec<(&str, &str)> = files.iter().filter_map(|line| line[1..].rsplit_once(" | ")).collect();
    let wide = split.iter().map(|(name, _)| name.chars().count()).max().unwrap_or(0);
    let number = |count: &str| if count.starts_with("Bin") { 3 } else { count.split(' ').next().unwrap_or("").len() };
    let digits = split.iter().map(|(_, count)| number(count)).max().unwrap_or(0);
    let line = |(name, count): &(&str, &str)| {
        let (gap, before) = (wide - name.chars().count(), digits - number(count));
        format!(" {name}{} | {}{count}", " ".repeat(gap), " ".repeat(before))
    };
    split.iter().map(line).collect()
}

fn one_back(lines: &[&str], known: &mut Known) -> Option<(usize, Vec<String>)> {
    let (first, rest) = lines.first()?.split_at(head(lines.first()?)?);
    let (who, date) = rest.strip_prefix(", ")?.rsplit_once(", ")?;
    let who = match who.rfind(" <").filter(|_| who.ends_with('>')) {
        Some(at) => {
            let (name, mail) = who.split_at(at);
            known.retain(|(have, _)| have != name);
            known.push((name.into(), mail.into()));
            who.to_string()
        }
        None => known.iter().find(|(name, _)| name == who).map(|(name, mail)| format!("{name}{mail}"))?,
    };
    let mut out = vec![first.to_string()];
    let merge = lines.get(1).filter(|line| line.starts_with(MERGE));
    out.extend(merge.map(|line| line.to_string()));
    out.extend([format!("{AUTHOR}{who}"), format!("{DATE}{date}"), String::new()]);
    let from = 1 + usize::from(merge.is_some());
    let end = from + lines[from..].iter().take_while(|line| line.is_empty() || line.starts_with(' ')).count();
    let end = end - lines[from..end].iter().rev().take_while(|line| line.is_empty()).count();
    let body = &lines[from..end];
    let files = body.split_last().filter(|(sum, _)| is_sum(sum)).map_or(0, |(_, before)| {
        before.iter().rev().take_while(|line| counted(line).is_some_and(|short| short == ***line)).count()
    });
    let said = body.len() - if files > 0 { files + 1 } else { 0 };
    out.extend(body[..said].iter().map(|line| format!("{INDENT}{}", line.strip_prefix(' ').unwrap_or(line))));
    if files > 0 {
        out.push(String::new());
        out.extend(columns(&body[said..body.len() - 1]));
        out.push(body[body.len() - 1].into());
    }
    (said > 0).then_some((end, out))
}

/// Reads all commits that follow each other. Git writes an empty line between two of them.
pub fn back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let mut known = Known::new();
    let (mut at, mut out) = one_back(lines, &mut known)?;
    while let Some((count, more)) = one_back(&lines[at..], &mut known) {
        out.push(String::new());
        out.extend(more);
        at += count;
    }
    Some((at, out))
}
