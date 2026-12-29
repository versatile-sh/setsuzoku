//! Tells a log from every other text. In every doubt it is no log.

use std::collections::BTreeSet;

const DEEPEST: usize = 60;
const FEWEST: usize = 5;
const OF_A_CHANGE: [&str; 3] = ["diff --git ", "@@ -", "+++ "];
const KEYS: [&str; 4] = ["ts", "time", "timestamp", "@timestamp"];

/// Whether three of five lines have a time near their start, after words that come again from line to line.
pub fn is_log(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    if text.trim_start().starts_with('<')
        || lines.iter().any(|line| OF_A_CHANGE.iter().any(|start| line.starts_with(start)) || line.contains(" --> "))
    {
        return false;
    }
    let starts: Vec<String> = lines.iter().filter_map(|line| before_the_clock(line)).collect();
    let different = starts.iter().collect::<BTreeSet<_>>().len();
    starts.len() >= FEWEST && starts.len() * 5 >= lines.len() * 3 && different * 2 <= starts.len() && !is_table(&lines)
}

/// What stands before the clock of a line, with each number as one zero. Nothing where a log line does not start so.
fn before_the_clock(line: &str) -> Option<String> {
    let mut places = line.char_indices().map(|(at, _)| at).take_while(|at| *at <= DEEPEST);
    let before = &line[..places.find(|at| is_clock(line.as_bytes(), *at))?];
    let of_a_field = names_a_time(before);
    let of_a_value = !of_a_field && before.contains(['"', '\'', '`', ',', ';', '(']);
    if of_a_value || before.starts_with(['|', '#', '<', '+', '/', '*']) || is_mode(before.as_bytes()) {
        return None;
    }
    let mut start = String::new();
    for letter in before.chars() {
        let letter = if letter.is_ascii_digit() { '0' } else { letter };
        if letter != '0' || !start.ends_with('0') {
            start.push(letter);
        }
    }
    Some(start)
}

/// Hours, minutes and seconds with colons, and no longer number on either side.
fn is_clock(line: &[u8], at: usize) -> bool {
    let digits =
        |from: usize| line.get(from..).map_or(0, |rest| rest.iter().take_while(|b| b.is_ascii_digit()).count());
    let within_a_number = match line[..at] {
        [.., b'0'..=b'9'] => true,
        [.., b':'] => !ends_a_date(&line[..at]),
        _ => false,
    };
    let minutes = at + digits(at) + 1;
    !within_a_number
        && (2..=3).contains(&(minutes - at))
        && line.get(minutes - 1) == Some(&b':')
        && digits(minutes) == 2
        && line.get(minutes + 2) == Some(&b':')
        && digits(minutes + 3) == 2
        && line.get(minutes + 5) != Some(&b':')
}

/// Whether a colon ends a date like `02/Jan/2026:`.
fn ends_a_date(before: &[u8]) -> bool {
    matches!(before, [.., b'/', _, _, _, b'/', b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', b':'])
}

/// Whether the text before a clock is the start of a field with a name such as `time="` or `"ts":"`.
fn names_a_time(before: &str) -> bool {
    let before = before.trim_end_matches(|letter: char| letter.is_ascii_digit() || "T -/.".contains(letter));
    let name = before.trim_end_matches('"').trim_end_matches([':', '=', ' ']).trim_end_matches('"');
    name.len() < before.len() && KEYS.contains(&name.rsplit([' ', ',', '{', '"']).next().unwrap_or_default())
}

/// Whether a line starts like one of `ls -l`.
fn is_mode(before: &[u8]) -> bool {
    before.len() > 10 && b"-dlbcps".contains(&before[0]) && before[1..10].iter().all(|byte| b"rwxsStT-".contains(byte))
}

/// Whether each line has as many commas, semicolons or tabs as the first one, which names the columns.
fn is_table(lines: &[&str]) -> bool {
    let has_names = lines.first().is_some_and(|first| before_the_clock(first).is_none());
    [',', ';', '\t'].iter().any(|mark| {
        let count = |line: &str| line.matches(*mark).count();
        let first = lines.first().map_or(0, |line| count(line));
        first > 0 && (has_names || first > 1 && *mark != '\t') && lines.iter().all(|line| count(line) == first)
    })
}
