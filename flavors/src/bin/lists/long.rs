//! What `ls -l` prints: mode, links, owner and group once for each kind of file, and the time only where it is another one.

use std::collections::HashMap;

const TITLE: &str = "ls -l";
const ALL: &str = " of ";
const TIME: &str = "; ";
const UNLESS: &str = " unless said";
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";
const MANY: &str = "N";
const SAID: &str = " (N comes first)";
const SIZE: &str = " size ";
/// The kind that most files have needs no letter. Its lines begin with the size, so with a digit.
const NONE: &str = "no letter = ";
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// One file of a long list. `who` is everything before the size.
struct Row<'a> {
    who: [&'a str; 4],
    size: &'a str,
    time: String,
    name: &'a str,
}

impl<'a> Row<'a> {
    fn read(line: &'a str) -> Option<Self> {
        let mut rest = line;
        let mut word = || {
            let (word, after) = rest.split_once(' ')?;
            rest = after.trim_start_matches(' ');
            Some(word)
        };
        let who = [word()?, word()?, word()?, word()?];
        let is_mode = who[0].len() >= 10 && who[0].starts_with(['-', 'd', 'l', 'p', 's']) && who[0].is_ascii();
        let size = word()?;
        let [month, day] = [word()?, word()?];
        let time = format!("{month} {day} {}", next(&mut rest).ok()?);
        let is_row = is_mode && who[1].bytes().all(|b| b.is_ascii_digit()) && is_time(&time) && is_size(size);
        (is_row && !rest.is_empty()).then_some(Row { who, size, time, name: rest })
    }

    fn write(&self, wide: [usize; 4]) -> String {
        let [mode, links, owner, group] = self.who;
        let time: Vec<&str> = self.time.split(' ').collect();
        let [a, b, c, d] = wide;
        let (size, name) = (self.size, self.name);
        format!(
            "{mode} {links:>a$} {owner:<b$} {group:<c$} {size:>d$} {} {:>2} {:>5} {name}",
            time[0], time[1], time[2]
        )
    }
}

fn is_size(word: &str) -> bool {
    begins_with_digit(word) && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')
}

fn begins_with_digit(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit())
}

fn is_time(time: &str) -> bool {
    let words: Vec<&str> = time.split(' ').collect();
    let digits = |word: &str| !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit() || b == b':');
    matches!(words[..], [month, day, hour] if MONTHS.contains(&month) && digits(day) && digits(hour))
}

/// What the files with one letter share. `N` stands for links that differ, and then each line has its own.
#[derive(Clone, Copy, PartialEq)]
struct Kind<'a> {
    who: [&'a str; 4],
    size: Option<&'a str>,
}

/// The kind of a file: links and size belong to it when all files with this mode, owner and group have the same.
fn kind_of<'a>(row: &Row<'a>, rows: &[Result<Row<'a>, &str>]) -> Kind<'a> {
    let [mode, links, owner, group] = row.who;
    let alike: Vec<&Row> =
        rows.iter().flatten().filter(|r| (r.who[0], r.who[2], r.who[3]) == (mode, owner, group)).collect();
    let links = if alike.iter().all(|other| other.who[1] == links) { links } else { MANY };
    let one = alike.len() > 1 && alike.iter().all(|other| other.size == row.size);
    Kind { who: [mode, links, owner, group], size: one.then_some(row.size) }
}

/// Whether a text is what `ls -l` prints. The first lines can name a folder and its size.
pub fn is_long(text: &str) -> bool {
    text.split('\n').take(4).any(|line| Row::read(line).is_some())
}

/// Whether a text is what `shorten` writes.
pub fn is_short(short: &str) -> bool {
    short.strip_prefix(TITLE).is_some_and(|rest| rest.starts_with([';', '\n']) || rest.starts_with(ALL))
}

pub fn shorten(text: &str) -> Result<String, String> {
    let rows: Vec<Result<Row, &str>> = text.split('\n').map(|line| Row::read(line).ok_or(line)).collect();
    let mut kinds: Vec<Kind> = Vec::new();
    let mut letters = HashMap::new();
    let mut times: HashMap<&str, usize> = HashMap::new();
    for row in rows.iter().flatten() {
        letters.entry(row.who).or_insert_with(|| {
            let kind = kind_of(row, &rows);
            kinds.iter().position(|have| *have == kind).unwrap_or_else(|| {
                kinds.push(kind);
                kinds.len() - 1
            })
        });
        *times.entry(&row.time).or_default() += 1;
    }
    let [_, _, owner, group] = kinds.first().ok_or("no line of ls -l")?.who;
    if kinds.len() > LETTERS.len() {
        return Err("more kinds of files than letters".into());
    }
    let mut counts = vec![0; kinds.len()];
    rows.iter().flatten().for_each(|row| counts[letters[&row.who]] += 1);
    let most = (0..kinds.len()).filter(|at| kinds[*at].who[1] != MANY && kinds[*at].size.is_none());
    let most = most.max_by_key(|at| (counts[*at], std::cmp::Reverse(*at)));
    let one = kinds.iter().all(|kind| kind.who[2..] == [owner, group]);
    let usual = times.iter().filter(|(_, count)| **count > 1).max_by_key(|(time, count)| (**count, **time));
    let usual = usual.map_or("", |(time, _)| time);
    let mut out = String::from(TITLE);
    if one {
        out.push_str(&format!("{ALL}{owner} {group}"));
    }
    if !usual.is_empty() {
        out.push_str(&format!("{TIME}{usual}{UNLESS}"));
    }
    for (at, Kind { who, size }) in kinds.iter().enumerate() {
        out.push('\n');
        out.push_str(&if most == Some(at) { NONE.into() } else { format!("{} = ", &LETTERS[at..=at]) });
        out.push_str(&who[..if one { 2 } else { 4 }].join(" "));
        out.push_str(&size.map_or(String::new(), |size| format!("{SIZE}{size}")));
        out.push_str(if who[1] == MANY { SAID } else { "" });
    }
    for row in &rows {
        out.push('\n');
        match row {
            Err(line) if letter_of(line).is_some() || begins_with_digit(line) => {
                return Err(format!("a line that looks shortened: {line:?}"));
            }
            Err(line) => out.push_str(line),
            Ok(row) => {
                let place = letters[&row.who];
                let kind = kinds[place];
                let links = (kind.who[1] == MANY).then_some(row.who[1]);
                let size = kind.size.is_none().then_some(row.size);
                let time = (row.time != usual).then_some(row.time.as_str());
                let letter = (most != Some(place)).then_some(&LETTERS[place..=place]);
                let words = [letter, links, size, time, Some(row.name)];
                out.push_str(&words.into_iter().flatten().collect::<Vec<_>>().join(" "));
            }
        }
    }
    Ok(out)
}

fn letter_of(line: &str) -> Option<(usize, &str)> {
    let (letter, rest) = line.split_once(' ')?;
    match letter.as_bytes() {
        [letter @ b'a'..=b'z'] => Some(((letter - b'a') as usize, rest)),
        _ => None,
    }
}

/// The next word, and the text goes on after its space.
fn next<'a>(rest: &mut &'a str) -> Result<&'a str, String> {
    let (word, after) = rest.split_once(' ').ok_or("a line that ends too early")?;
    *rest = after;
    Ok(word)
}

fn kind_back<'a>(said: &'a str, all: &[&'a str]) -> Option<Kind<'a>> {
    let said = said.trim_end_matches(SAID);
    let (who, size) = said.split_once(SIZE).map_or((said, None), |(who, size)| (who, Some(size)));
    let who: Vec<&str> = who.split(' ').chain(all.iter().copied()).collect();
    Some(Kind { who: who.try_into().ok()?, size })
}

pub fn back(short: &str) -> Result<String, String> {
    let mut lines = short.split('\n').peekable();
    let first = lines.next().and_then(|line| line.strip_prefix(TITLE)).ok_or("the first line is not of ls -l")?;
    let (all, usual) = first.split_once(TIME).unwrap_or((first, ""));
    let usual = usual.trim_end_matches(UNLESS);
    let all: Vec<&str> = all.strip_prefix(ALL).map_or(Vec::new(), |all| all.split(' ').collect());
    let mut kinds: Vec<Kind> = Vec::new();
    let mut most = None;
    while let Some(line) = lines.peek().copied() {
        let said = line.strip_prefix(NONE);
        if said.is_some() {
            most = Some(kinds.len());
        }
        let Some(said) = said.or_else(|| letter_of(line)?.1.strip_prefix("= ")) else { break };
        kinds.push(kind_back(said, &all).ok_or("a kind of files without its words")?);
        lines.next();
    }
    let mut rows: Vec<Result<Row, &str>> = Vec::new();
    for line in lines {
        let short = letter_of(line).or_else(|| most.filter(|_| begins_with_digit(line)).map(|most| (most, line)));
        let Some((kind, mut rest)) = short else {
            rows.push(Err(line));
            continue;
        };
        let Kind { mut who, size } = *kinds.get(kind).ok_or("a letter that nobody explained")?;
        if who[1] == MANY {
            who[1] = next(&mut rest)?;
        }
        let size = size.map_or_else(|| next(&mut rest), Ok)?;
        let own = rest.match_indices(' ').nth(2).map(|(at, _)| rest.split_at(at)).filter(|(time, _)| is_time(time));
        let (time, name) = own.map_or((usual, rest), |(time, name)| (time, &name[1..]));
        if !is_time(time) {
            return Err("a file without a time".into());
        }
        rows.push(Ok(Row { who, size, time: time.into(), name }));
    }
    let mut out = Vec::new();
    for part in folders(&rows) {
        let most = |of: fn(&Row) -> usize| part.iter().flatten().map(of).max().unwrap_or(0);
        let wide = [
            most(|r| r.who[1].len()),
            most(|r| r.who[2].chars().count()),
            most(|r| r.who[3].chars().count()),
            most(|r| r.size.len()),
        ];
        let lines: Vec<String> =
            part.iter().map(|row| row.as_ref().map_or_else(|line| line.to_string(), |row| row.write(wide))).collect();
        out.push(lines.join("\n"));
    }
    Ok(out.join("\n"))
}

/// The files of each folder. A blank line before a name with a colon ends one, and each has columns of its own.
fn folders<'a, 'b>(rows: &'b [Result<Row<'a>, &'a str>]) -> Vec<&'b [Result<Row<'a>, &'a str>]> {
    let is_next = |at: &usize| {
        let named = matches!(rows.get(at + 1), Some(Err(line)) if line.ends_with(':'));
        named && matches!(rows[*at], Err(""))
    };
    let mut parts = Vec::new();
    let mut from = 0;
    for at in (0..rows.len()).filter(is_next) {
        parts.push(&rows[from..=at]);
        from = at + 1;
    }
    parts.push(&rows[from..]);
    parts
}
