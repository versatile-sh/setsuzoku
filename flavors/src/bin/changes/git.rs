//! What `git diff` and `git show` print, line by line. Anything unknown is an error, and then the original stays.

pub use crate::short::COMMIT;
use crate::short::{ID, NOTE, Part};
use std::iter::Peekable;
use std::str::Split;

pub const FILE: &str = "diff --git ";

const HUNK: &str = "@@ -";
const ABOUT_A_FILE: [&str; 9] = [
    "old mode ",
    "new mode ",
    "new file mode ",
    "deleted file mode ",
    "similarity index ",
    "dissimilarity index ",
    "rename from ",
    "copy from ",
    "Binary files ",
];
const MONTHS: &str = "JanFebMarAprMayJunJulAugSepOctNovDec";

/// So many unchanged lines git prints after the last change of a hunk, unless somebody asks for more.
const AFTER: usize = 3;

type Lines<'a> = Peekable<Split<'a, char>>;

/// Claude Code cuts empty lines at the end, and in a hunk those are unchanged ones. So many as its head counts come back.
pub fn read(text: &str) -> Result<Vec<Part>, String> {
    let done = read_whole(text);
    if done.is_ok() || text.ends_with(char::is_whitespace) {
        return done;
    }
    let seen = text.rsplit('\n').take_while(|line| line.starts_with(' ')).count();
    let with_empty = |count| read_whole(&(text.to_owned() + &"\n ".repeat(count))).ok();
    (1..=AFTER.saturating_sub(seen)).find_map(with_empty).map_or(done, Ok)
}

fn read_whole(text: &str) -> Result<Vec<Part>, String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n').peekable();
    let mut parts = Vec::new();
    while let Some(line) = lines.next() {
        if let Some(names) = line.strip_prefix(FILE) {
            file(names, &mut lines, &mut parts)?;
        } else if let Some(id) = line.strip_prefix(COMMIT) {
            commit(id, &mut lines, &mut parts)?;
        } else if !line.is_empty() || lines.peek().is_some_and(|next| !next.starts_with(COMMIT)) {
            return Err(format!("not a line of git diff: {line:?}"));
        }
    }
    Ok(parts)
}

fn commit(id: &str, lines: &mut Lines, parts: &mut Vec<Part>) -> Result<(), String> {
    let (id, names) = id.split_at_checked(ID).ok_or("a short commit id")?;
    let names = names.trim_start_matches(|c: char| c.is_ascii_hexdigit());
    let (mut author, mut day, mut merge) = (None, None, None);
    for line in lines.by_ref().take_while(|line| !line.is_empty()) {
        match line.split_once(':') {
            Some(("Author", who)) => author = Some(who.rsplit_once(" <").map_or(who, |(name, _)| name).trim()),
            Some(("Date", time)) => day = Some(day_of(time.trim())),
            Some(("Merge", _)) => merge = Some(line),
            _ => return Err(format!("not a line about a commit: {line:?}")),
        }
    }
    let (author, day) = author.zip(day).ok_or("a commit without author and date")?;
    parts.push(Part::Said(format!("{COMMIT}{id} {author} {day}{names}")));
    parts.extend(merge.map(|line| Part::Said(line.into())));
    let mut blank = 0;
    while let Some(line) = lines.next_if(|line| line.is_empty() || line.starts_with("    ")) {
        let Some(said) = line.strip_prefix("    ") else {
            blank += 1;
            continue;
        };
        parts.extend((0..std::mem::take(&mut blank)).map(|_| Part::Said(String::new())));
        parts.push(Part::Said(said.into()));
    }
    Ok(())
}

/// `Thu Dec 24 10:12:33 2026 +0100` as `2026-12-24`. Another way to write a time stays as it is.
fn day_of(time: &str) -> String {
    let words: Vec<&str> = time.split(' ').filter(|word| !word.is_empty()).collect();
    let [_, month, day, _, year, _] = words[..] else { return time.into() };
    match (MONTHS.find(month), day.parse::<u8>()) {
        (Some(at), Ok(day)) if month.len() == 3 && at % 3 == 0 => format!("{year}-{:02}-{day:02}", at / 3 + 1),
        _ => time.into(),
    }
}

fn file(names: &str, lines: &mut Lines, parts: &mut Vec<Part>) -> Result<(), String> {
    let mut about = Vec::new();
    let mut renamed = None;
    while let Some(line) = lines.next_if(|line| !line.is_empty() && !line.starts_with(HUNK) && !line.starts_with(FILE))
    {
        if let Some(name) = line.strip_prefix("rename to ").or(line.strip_prefix("copy to ")) {
            renamed = Some(name);
        } else if ABOUT_A_FILE.iter().any(|start| line.starts_with(start)) {
            about.push(line);
        } else if !["index ", "--- ", "+++ "].iter().any(|start| line.starts_with(start)) {
            return Err(format!("not a line about a file: {line:?}"));
        }
    }
    let name = renamed.or_else(|| same_name(names)).ok_or_else(|| format!("which file is it: {names:?}"))?;
    let about = if about.is_empty() { String::new() } else { format!(" ({})", about.join(", ")) };
    parts.push(Part::File(format!("{name}{about}")));
    let mut place = "";
    while let Some(head) = lines.next_if(|line| line.starts_with(HUNK)) {
        let hunk = Hunk::read(head).ok_or_else(|| format!("not the head of a hunk: {head:?}"))?;
        if !hunk.place.is_empty() && hunk.place != place {
            place = hunk.place;
            parts.push(Part::Place(place.into()));
        }
        hunk.body(lines, parts)?;
    }
    Ok(())
}

/// The name in `a/NAME b/NAME`. Git writes other letters, or none, when the settings say so.
fn same_name(names: &str) -> Option<&str> {
    let (old, new) = names.split_at_checked(names.len() / 2)?;
    let new = new.strip_prefix(' ')?;
    let name = match (old.split_once('/'), new.split_once('/')) {
        (Some((a, old)), Some((b, name))) if a.len() == 1 && b.len() == 1 && a != b && old == name => name,
        _ if old == new => new,
        _ => return None,
    };
    (!names.starts_with('"')).then_some(name)
}

struct Hunk<'a> {
    old: (usize, usize),
    new: (usize, usize),
    place: &'a str,
}

impl<'a> Hunk<'a> {
    fn read(head: &'a str) -> Option<Self> {
        let (ranges, place) = head.strip_prefix(HUNK)?.split_once(" @@")?;
        let (old, new) = ranges.split_once(" +")?;
        let range = |text: &str| {
            let (from, count) = text.split_once(',').unwrap_or((text, "1"));
            Some((from.parse().ok()?, count.parse().ok()?))
        };
        Some(Self { old: range(old)?, new: range(new)?, place: place.trim() })
    }

    fn body(self, lines: &mut Lines, parts: &mut Vec<Part>) -> Result<(), String> {
        let ((mut old, mut olds), (mut new, mut news)) = (self.old, self.new);
        let mut before = ' ';
        while olds > 0 || news > 0 {
            let line = lines.next().ok_or("the end is missing")?;
            let sign = line.chars().next().unwrap_or(' ');
            let number = if sign == '-' { old } else { new };
            match sign {
                '-' if olds > 0 => (old, olds) = (old + 1, olds - 1),
                '+' if news > 0 => (new, news) = (new + 1, news - 1),
                ' ' if olds > 0 && news > 0 => (old, olds, new, news) = (old + 1, olds - 1, new + 1, news - 1),
                '\\' => parts.push(Part::Note(line.into())),
                _ => return Err(format!("not a line of a hunk: {line:?}")),
            }
            if matches!(sign, '-' | '+') {
                match parts.last_mut() {
                    Some(Part::Block { lines, .. }) if sign == before => lines.push(line[1..].into()),
                    _ => parts.push(Part::Block { sign, number, lines: vec![line[1..].into()] }),
                }
            }
            before = sign;
        }
        if let Some(note) = lines.next_if(|line| line.starts_with(NOTE)) {
            parts.push(Part::Note(note.into()));
        }
        Ok(())
    }
}
