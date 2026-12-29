//! A name for a text that many lines start with after their time.

use std::collections::HashMap;

use crate::times::short_time;

const MOST_NAMES: usize = 40;
const SHORTEST: usize = 12;
const LONGEST: usize = 220;
const LEAST_GAIN: isize = 60;
const PRICE: isize = 6;

/// The names, one in each line, and the lines with them.
pub fn write(mut lines: Vec<String>) -> (Vec<String>, Vec<String>) {
    let texts = lines.clone();
    let mut open: Vec<Option<&str>> = texts.iter().map(|line| text_of(line)).collect();
    let mut counts: HashMap<&str, isize> = HashMap::new();
    for start in open.iter().flatten().flat_map(|text| starts(text)) {
        *counts.entry(start).or_default() += 1;
    }
    counts.retain(|_, count| *count > 1);
    let mut names = Vec::new();
    while names.len() < MOST_NAMES {
        let gain = |start: &str, count: isize| (count - 1) * start.len() as isize - (count + 1) * PRICE;
        let best = counts.iter().map(|(start, count)| (gain(start, *count), *start)).max();
        let Some((_, start)) = best.filter(|(gain, _)| *gain >= LEAST_GAIN) else { break };
        names.push(format!("~{} = {start}", names.len() + 1));
        for (line, text) in lines.iter_mut().zip(&mut open) {
            let Some(rest) = text.and_then(|text| text.strip_prefix(start)) else { continue };
            for known in text.take().into_iter().flat_map(starts) {
                counts.entry(known).and_modify(|count| *count -= 1);
            }
            let time = &line[..line.len() - start.len() - rest.len()];
            let gap = if rest.is_empty() { "" } else { " " };
            *line = format!("{time}~{}{gap}{rest}", names.len());
        }
    }
    (names, lines)
}

fn text_of(line: &str) -> Option<&str> {
    let time = short_time(line);
    let text = if time > 0 { line.get(time + 1..)? } else { line };
    (!line.starts_with('=')).then_some(text)
}

/// The starts of a text that end at a mark, and the whole text when it is not long.
fn starts(text: &str) -> impl Iterator<Item = &str> {
    let bytes = text.as_bytes();
    let mark = |at: usize| matches!(bytes.get(at), Some(b' ' | b'\t' | b':' | b']' | b')' | b'=' | b'/'));
    let whole = (SHORTEST..=LONGEST).contains(&text.len()) && !mark(text.len() - 1);
    (SHORTEST..=text.len().min(LONGEST))
        .filter(move |end| mark(end - 1) && !mark(*end))
        .map(|end| &text[..end])
        .chain(whole.then_some(text))
}

/// The lines without the names, or nothing when a name is not explained.
pub fn read<'a>(names: &[&str], lines: impl Iterator<Item = &'a str>) -> Option<Vec<String>> {
    let starts: Vec<&str> =
        names.iter().map(|name| name.split_once(" = ").map(|(_, start)| start)).collect::<Option<_>>()?;
    lines.map(|line| spelled(&starts, line)).collect()
}

fn spelled(starts: &[&str], line: &str) -> Option<String> {
    let time = short_time(line);
    let from = if time > 0 { (time + 1).min(line.len()) } else { 0 };
    let (time, text) = line.split_at(from);
    let Some(named) = text.strip_prefix('~') else { return Some(line.into()) };
    let (number, rest) = named.split_once(' ').unwrap_or((named, ""));
    let start = number.parse::<usize>().ok()?.checked_sub(1).and_then(|at| starts.get(at))?;
    Some([time, start, rest].concat())
}
