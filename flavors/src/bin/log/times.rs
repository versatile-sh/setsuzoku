//! The time at the start of each line, written only where it differs from the line above.

const DEEPEST: usize = 60;
const FEWEST: usize = 5;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// A line with a time, cut into the pieces that can repeat and the text after them.
#[derive(Clone, Copy, PartialEq)]
struct Line<'a> {
    before: &'a str,
    clock: &'a str,
    fraction: &'a str,
    zone: &'a str,
    gap: &'a str,
    rest: &'a str,
}

impl<'a> Line<'a> {
    fn read(line: &'a str) -> Option<Line<'a>> {
        let starts = line.char_indices().map(|(at, _)| at).take_while(|at| *at <= DEEPEST);
        let (clock_at, clock) = starts.into_iter().find_map(|at| {
            if within_a_number(&line.as_bytes()[..at]) {
                return None;
            }
            let from = at + date(&line[at..]);
            clock(&line[from..]).map(|long| (from, long))
        })?;
        let (before, tail) = line.split_at(clock_at);
        let (clock, tail) = tail.split_at(clock);
        let (fraction, tail) = tail.split_at(fraction(tail));
        let (zone, tail) = tail.split_at(zone(tail));
        let (gap, rest) = tail.split_at(gap(tail));
        Some(Line { before, clock, fraction, zone, gap, rest })
    }

    fn ends(&self) -> bool {
        self.gap.is_empty() && self.rest.is_empty()
    }

    fn follows(&self, last: &Line) -> bool {
        self.before == last.before
            && self.zone == last.zone
            && self.fraction.is_empty() == last.fraction.is_empty()
            && (self.gap == last.gap || self.ends())
    }
}

fn within_a_number(before: &[u8]) -> bool {
    matches!(before, [.., b'0'..=b'9'] | [.., b'0'..=b'9', b':'])
}

fn digits(text: &str) -> usize {
    text.bytes().take_while(u8::is_ascii_digit).count()
}

/// The length of numbers of these sizes with one of the marks between two of them.
fn numbers(text: &str, sizes: &[usize], marks: &[u8]) -> Option<usize> {
    let mut at = 0;
    for (index, size) in sizes.iter().enumerate() {
        if index > 0 {
            let mark = text.as_bytes().get(at)?;
            if !marks.contains(mark) {
                return None;
            }
            at += 1;
        }
        if digits(&text[at..]) != *size {
            return None;
        }
        at += size;
    }
    Some(at)
}

fn clock(text: &str) -> Option<usize> {
    let long = [[2, 2, 2], [1, 2, 2]].iter().find_map(|sizes| numbers(text, sizes, b":"))?;
    (text.as_bytes().get(long) != Some(&b':')).then_some(long)
}

fn word<'a>(text: &str, words: &[&'a str]) -> Option<&'a str> {
    words.iter().copied().find(|word| text.starts_with(word))
}

fn named(text: &str) -> Option<usize> {
    let mut at = word(text, &DAYS).filter(|day| text[day.len()..].starts_with(' ')).map_or(0, |day| day.len() + 1);
    at += word(&text[at..], &MONTHS)?.len();
    at += text[at..].starts_with("  ").then_some(2).or(text[at..].starts_with(' ').then_some(1))?;
    let day = digits(&text[at..]);
    if !(1..=2).contains(&day) {
        return None;
    }
    at += day;
    Some(at + if text[at..].starts_with(' ') && digits(&text[at + 1..]) == 4 { 5 } else { 0 })
}

fn slashed(text: &str) -> Option<usize> {
    let day = numbers(text, &[2], b"")? + 1;
    let month = word(text.get(day..)?, &MONTHS)?;
    let year = day + month.len() + 1;
    (text.as_bytes()[2] == b'/' && text.get(year..).is_some_and(|rest| digits(rest) == 4)).then_some(year + 4)
}

/// The length of a date with the mark before the clock, or 0.
fn date(text: &str) -> usize {
    let shapes: [&[usize]; 5] = [&[4, 2, 2], &[2, 2, 4], &[2, 2, 2], &[6], &[2, 2]];
    let found = shapes.iter().find_map(|sizes| numbers(text, sizes, b"-/."));
    let Some(long) = found.or_else(|| named(text)).or_else(|| slashed(text)) else { return 0 };
    [" - ", "T", ", ", " ", ":"]
        .iter()
        .find(|mark| text[long..].starts_with(**mark))
        .map_or(0, |mark| long + mark.len())
}

fn fraction(text: &str) -> usize {
    let count = text.get(1..).map_or(0, digits);
    if text.starts_with(['.', ',']) && (1..=9).contains(&count) { 1 + count } else { 0 }
}

fn zone(text: &str) -> usize {
    let bytes = text.as_bytes();
    if let Some(mark) = word(text, &["Z", " UTC", " AM", " PM", "AM", "PM"]) {
        return mark.len();
    }
    let mut at = usize::from(bytes.first() == Some(&b' '));
    let open = bytes.get(at) == Some(&b'(');
    at += usize::from(open);
    if !matches!(bytes.get(at), Some(b'+' | b'-')) {
        let year = at == 1 && digits(&text[1..]) == 4 && bytes.get(5) == Some(&b']');
        return if year { 5 } else { 0 };
    }
    at += 1;
    let Some(long) = numbers(&text[at..], &[2, 2], b":")
        .or_else(|| numbers(&text[at..], &[4], b""))
        .or_else(|| numbers(&text[at..], &[2], b"").filter(|_| open))
    else {
        return 0;
    };
    at += long;
    if open && bytes.get(at) != Some(&b')') { 0 } else { at + usize::from(open) }
}

fn gap(text: &str) -> usize {
    let mut at = text.bytes().take_while(|byte| matches!(byte, b')' | b']')).count();
    for marks in [&b":,"[..], b" \t"] {
        at += usize::from(text.as_bytes().get(at).is_some_and(|byte| marks.contains(byte)));
    }
    at + word(&text[at..], &["| ", "- "]).map_or(0, str::len)
}

/// The length of the time at the start of a short line, or 0.
pub fn short_time(line: &str) -> usize {
    let clock = clock(line).unwrap_or(0);
    let long = clock + fraction(&line[clock..]);
    if matches!(line.as_bytes().get(long), None | Some(b' ')) { long } else { 0 }
}

/// The text with no more than three digits after the second in the time at the start of a line.
pub fn cut(text: &str) -> String {
    let cut = |line: &str| match Line::read(line) {
        Some(Line { before, clock, fraction, zone, gap, rest }) if fraction.len() > 4 => {
            [before, clock, &fraction[..4], zone, gap, rest].concat()
        }
        _ => line.to_string(),
    };
    text.split('\n').map(cut).collect::<Vec<_>>().join("\n")
}

/// Each line with only the part of its time that is new.
pub fn write(text: &str) -> Option<Vec<String>> {
    let mut last: Option<Line> = None;
    let mut timed = 0;
    let mut out = Vec::new();
    for line in text.split('\n') {
        let Some(now) = Line::read(line) else {
            out.push(format!("|{line}"));
            continue;
        };
        timed += 1;
        match last {
            Some(last) if now.follows(&last) && !now.rest.starts_with('~') => out.push(shorter(&now, &last)),
            _ => out.push(format!("={line}")),
        }
        let gap = last.filter(|last| now.ends() && now.follows(last)).map_or(now.gap, |last| last.gap);
        last = Some(Line { gap, ..now });
    }
    if out.last().is_some_and(String::is_empty) {
        let whole = text.split('\n').next_back()?;
        *out.last_mut()? = format!("={whole}");
    }
    (timed >= FEWEST).then_some(out)
}

fn shorter(now: &Line, last: &Line) -> String {
    let Line { clock, fraction, rest, .. } = *now;
    let misread = now.ends() || rest.starts_with(['|', '=']) || short_time(rest) > 0;
    let time = if clock != last.clock {
        [clock, fraction].concat()
    } else if fraction != last.fraction || misread {
        (if fraction.is_empty() { clock } else { fraction }).to_string()
    } else {
        return rest.to_string();
    };
    if now.ends() { time } else { [&time, " ", rest].concat() }
}

/// The original of lines that `write` made.
pub fn read(lines: &[String]) -> Option<String> {
    let mut last: Option<Line> = None;
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        if let Some(line) = line.strip_prefix('|') {
            out.push(line.into());
            continue;
        }
        if let Some(line) = line.strip_prefix('=') {
            last = Some(Line::read(line)?);
            out.push(line.into());
            continue;
        }
        let known = last.as_mut()?;
        let time = short_time(line);
        if time > 0 {
            let clock = clock(line).unwrap_or(0);
            if clock > 0 {
                known.clock = &line[..clock];
            }
            known.fraction = &line[clock..time];
        }
        let Line { before, clock, fraction, zone, gap, .. } = *known;
        let (gap, rest) = match (time, line.get(time + 1..)) {
            (0, _) => (gap, line.as_str()),
            (_, Some(rest)) => (gap, rest),
            (_, None) => ("", ""),
        };
        out.push([before, clock, fraction, zone, gap, rest].concat());
    }
    Some(out.join("\n"))
}
