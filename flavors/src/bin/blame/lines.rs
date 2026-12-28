//! What `git blame` prints: commit, author and time once above the lines that belong to them.

/// One line of `git blame`. `path` is there when the file had another name before.
#[derive(Clone, Copy, PartialEq)]
struct Origin<'a> {
    commit: &'a str,
    path: &'a str,
    author: &'a str,
    time: &'a str,
}

struct Line<'a> {
    from: Origin<'a>,
    number: &'a str,
    text: &'a str,
}

impl<'a> Line<'a> {
    fn read(line: &'a str) -> Option<Self> {
        let (start, rest) = line.split_once('(')?;
        let (commit, path) = start.split_once(' ')?;
        let path = path.trim_end_matches(' ');
        let line_after = |(at, _)| {
            let (about, number) = rest[..at].rsplit_once(' ')?;
            let about = about.trim_end_matches(' ');
            let (author, time) = about.split_at(time_at(about)?);
            let from = Origin { commit, path, author: author.trim_end_matches(' '), time };
            is_number(number).then_some(Line { from, number, text: &rest[at + 2..] })
        };
        let line = rest.match_indices(") ").find_map(line_after)?;
        (is_commit(commit) && !path.contains(' ')).then_some(line)
    }
}

/// Whether the last line has no text and not even the space before it.
pub fn is_empty(line: &str) -> bool {
    Line::read(line).is_none() && Line::read(&format!("{line} ")).is_some_and(|line| line.text.is_empty())
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

fn is_commit(word: &str) -> bool {
    let word = word.strip_prefix('^').unwrap_or(word);
    word.len() >= 7 && word.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Where the time begins: `2026-12-24 10:12:33 +0100`, or the day alone.
fn time_at(about: &str) -> Option<usize> {
    let fits = |form: &str| {
        let at = about.len().checked_sub(form.len())?;
        let same = |(have, want): (u8, u8)| match want {
            b'0' => have.is_ascii_digit(),
            b'+' => matches!(have, b'+' | b'-'),
            _ => have == want,
        };
        about.as_bytes()[at..].iter().copied().zip(form.bytes()).all(same).then_some(at)
    };
    fits("0000-00-00 00:00:00 +0000").or_else(|| fits("0000-00-00"))
}

pub fn shorten(text: &str) -> Result<String, String> {
    let mut out: Vec<String> = Vec::new();
    let mut known: Vec<Origin> = Vec::new();
    let mut last = None;
    for line in text.split('\n') {
        let Line { from, number, text } =
            Line::read(line).ok_or_else(|| format!("not a line of git blame: {line:?}"))?;
        if last != Some(from) {
            if known.contains(&from) {
                out.push(from.commit.into());
            } else {
                let path = if from.path.is_empty() { String::new() } else { format!(" {}", from.path) };
                out.push(format!("{}{path} ({} {})", from.commit, from.author, from.time));
                known.retain(|have| have.commit != from.commit);
                known.push(from);
            }
            last = Some(from);
        }
        out.push(format!("{number}:{text}"));
    }
    Ok(out.join("\n"))
}

pub fn back(short: &str) -> Result<String, String> {
    let mut known: Vec<Origin> = Vec::new();
    let mut from = None;
    let mut lines = Vec::new();
    for line in short.split('\n') {
        if let Some((number, text)) = line.split_once(':').filter(|(number, _)| is_number(number)) {
            lines.push(Line { from: from.ok_or("a line without a commit")?, number, text });
        } else if let Some((start, about)) = line.split_once(" (") {
            let about = about.strip_suffix(')').ok_or("a commit without its end")?;
            let (author, time) = about.split_at(time_at(about).ok_or("a commit without a time")?);
            let (commit, path) = start.split_once(' ').unwrap_or((start, ""));
            let origin = Origin { commit, path, author: author.trim_end_matches(' '), time };
            known.retain(|have| have.commit != commit);
            known.push(origin);
            from = Some(origin);
        } else {
            from = Some(*known.iter().find(|have| have.commit == line).ok_or("a commit that nobody explained")?);
        }
    }
    let most = |of: fn(&Line) -> usize| lines.iter().map(of).max().unwrap_or(0);
    let (path, author) = (most(|l| columns(l.from.path)), most(|l| columns(l.from.author)));
    let number = most(|l| l.number.len());
    let write = |line: &Line| {
        let Origin { commit, path: its, author: who, time } = line.from;
        let its = if path == 0 { String::new() } else { format!("{its}{} ", gap(its, path)) };
        let who = format!("{who}{}", gap(who, author));
        format!("{commit} {its}({who} {time} {:>number$}) {}", line.number, line.text)
    };
    Ok(lines.iter().map(write).collect::<Vec<_>>().join("\n"))
}

fn gap(word: &str, wide: usize) -> String {
    " ".repeat(wide - columns(word))
}

/// How wide git takes a word to be: letters of East Asia fill two columns, and an accent of its own none.
fn columns(word: &str) -> usize {
    let wide = |c: char| match c as u32 {
        0x300..=0x36f => 0,
        0x1100..=0x115f | 0x2e80..=0xa4cf | 0xac00..=0xd7a3 | 0xf900..=0xfaff => 2,
        0xfe30..=0xfe6f | 0xff00..=0xff60 | 0xffe0..=0xffe6 | 0x1f300..=0x1faff | 0x20000..=0x3fffd => 2,
        _ => 1,
    };
    word.chars().map(wide).sum()
}
