//! Gives a converted page its addresses back. A converter may write them anew, such as `%2F` for a `/` after the `?`,
//! and a server is free to read that as another address.

use std::borrow::Cow;

/// The Markdown with each address spelled as the page wrote it, or nothing when one cannot be told for certain.
/// Addresses in code, and spellings that Markdown cannot hold, stay as the converter wrote them.
pub fn put_back(page: &[u8], markdown: &[u8]) -> Option<Vec<u8>> {
    let page: Vec<(Vec<u8>, String)> =
        of_page(&String::from_utf8_lossy(page)).into_iter().map(|a| (decoded(&a), a)).collect();
    let markdown = std::str::from_utf8(markdown).ok()?;
    let found: Vec<(usize, usize, Vec<u8>)> =
        of_markdown(markdown).into_iter().map(|(from, to)| (from, to, decoded(&markdown[from..to]))).collect();
    let mut out = String::with_capacity(markdown.len());
    let mut done = 0;
    for (place, (from, to, key)) in found.iter().enumerate() {
        let written = &markdown[*from..*to];
        let same: Vec<&str> = page.iter().filter(|(k, _)| k == key).map(|(_, a)| a.as_str()).collect();
        let spelling = match same.as_slice() {
            [] if written.contains('%') => return None,
            [] => continue,
            [first, rest @ ..] if rest.iter().all(|a| a == first) => *first,
            all => {
                let here = found.iter().filter(|(.., k)| k == key).count();
                let before = found[..place].iter().filter(|(.., k)| k == key).count();
                if here != all.len() {
                    return None;
                }
                all[before]
            }
        };
        if !fits_markdown(spelling) {
            continue;
        }
        out.push_str(&markdown[done..*from]);
        out.push_str(spelling);
        done = *to;
    }
    out.push_str(&markdown[done..]);
    Some(out.into_bytes())
}

/// The addresses of `href` and `src` in the order of the page. Comments, scripts and styles do not count.
fn of_page(page: &str) -> Vec<String> {
    let lower = page.to_ascii_lowercase();
    let mut all = Vec::new();
    let mut at = 0;
    while let Some(open) = lower[at..].find('<') {
        at += open + 1;
        if let Some(comment) = lower[at..].strip_prefix("!--") {
            at += 3 + comment.find("-->").unwrap_or(comment.len());
            continue;
        }
        let name: String = lower[at..].chars().take_while(char::is_ascii_alphanumeric).collect();
        if name.is_empty() {
            continue;
        }
        at += name.len();
        at += attributes(&page[at..], |key, value| {
            if key.eq_ignore_ascii_case("href") || key.eq_ignore_ascii_case("src") {
                all.push(plain(value).trim().to_string());
            }
        });
        if name == "script" || name == "style" {
            at = lower[at..].find(&format!("</{name}")).map_or(lower.len(), |end| at + end);
        }
    }
    all
}

/// Reads the attributes of one tag and says how many bytes it took.
fn attributes(tag: &str, mut each: impl FnMut(&str, &str)) -> usize {
    let space = |c: char| c.is_ascii_whitespace() || c == '/';
    let mut rest = tag;
    loop {
        rest = rest.trim_start_matches(space);
        if rest.is_empty() || rest.starts_with(['>', '<']) {
            return tag.len() - rest.len();
        }
        let end = rest.find(|c: char| space(c) || c == '>' || c == '=').unwrap_or(rest.len()).max(1);
        let end = (end..=rest.len()).find(|i| rest.is_char_boundary(*i)).unwrap_or(rest.len());
        let (key, after) = rest.split_at(end);
        rest = after.trim_start();
        let Some(value) = rest.strip_prefix('=') else { continue };
        let value = value.trim_start();
        let (value, after) = match value.chars().next() {
            Some(mark @ ('"' | '\'')) => value[1..].split_once(mark).unwrap_or((&value[1..], "")),
            _ => value.split_at(value.find(|c: char| c.is_ascii_whitespace() || c == '>').unwrap_or(value.len())),
        };
        each(key, value);
        rest = after;
    }
}

/// The value with the character references that stand in addresses read; any other stays as it is.
fn plain(value: &str) -> Cow<'_, str> {
    if !value.contains('&') {
        return Cow::Borrowed(value);
    }
    let mut out = String::new();
    let mut rest = value;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        let named = after.split_once(';').and_then(|(name, tail)| Some((character(name)?, tail)));
        match named {
            Some((c, tail)) => {
                out.push(c);
                rest = tail;
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn character(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = name.strip_prefix('#')?;
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code)
        }
    }
}

/// The places of the destinations of links and images, outside fenced code and code in a line.
fn of_markdown(markdown: &str) -> Vec<(usize, usize)> {
    let mut all = Vec::new();
    let mut fence: Option<&str> = None;
    let mut start = 0;
    for line in markdown.split_inclusive('\n') {
        let text = line.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|mark| text.starts_with(mark));
        match (fence, mark) {
            (None, Some(mark)) => fence = Some(mark),
            (Some(open), Some(mark)) if open == mark => fence = None,
            (None, None) => in_line(line, start, &mut all),
            _ => {}
        }
        start += line.len();
    }
    all
}

fn in_line(line: &str, start: usize, all: &mut Vec<(usize, usize)>) {
    let bytes = line.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' {
            at += 2;
        } else if bytes[at] == b'`' {
            let ticks = bytes[at..].iter().take_while(|b| **b == b'`').count();
            let closed = line[at + ticks..].find(&line[at..at + ticks]);
            at += ticks + closed.map_or(0, |end| end + ticks);
        } else if bytes[at..].starts_with(b"](") {
            let from = at + 2;
            let to = bytes[from..].iter().position(|b| matches!(b, b')' | b' ' | b'\n')).map(|end| from + end);
            if let Some(to) = to.filter(|to| *to > from) {
                all.push((start + from, start + to));
            }
            at = from;
        } else {
            at += 1;
        }
    }
}

/// Whether the spelling can be the destination of a Markdown link: no space, no angle bracket, round brackets in pairs.
fn fits_markdown(address: &str) -> bool {
    let mut open = 0i32;
    !address.is_empty()
        && address.chars().all(|c| {
            open += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            open >= 0 && !c.is_whitespace() && !c.is_control() && !matches!(c, '<' | '>')
        })
        && open == 0
}

fn decoded(address: &str) -> Vec<u8> {
    let bytes = address.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let pair = (bytes[at] == b'%').then(|| address.get(at + 1..at + 3)).flatten();
        match pair.filter(|p| p.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|p| u8::from_str_radix(p, 16).ok()) {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    out
}
