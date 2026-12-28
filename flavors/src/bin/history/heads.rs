//! The four lines that git writes above the changes of a file, in one: `diff NAME OLD..NEW MODE`.

use crate::parts::Part;

const DIFF: &str = "diff ";
const ID: &str = "index ";
const NONE: &str = "/dev/null";
const NEW: &str = "new ";
const GONE: &str = "deleted ";
const ABOUT: &str = "file mode ";

pub fn find(lines: &[&str]) -> Vec<Part> {
    let mut parts = Vec::new();
    for at in 0..lines.len() {
        let known = lines[at].starts_with("diff --git ").then(|| one(&lines[at..])).flatten();
        if let Some((count, short)) = known {
            parts.push(Part { lines: at..at + count, short: vec![short] });
        }
    }
    parts
}

fn one(lines: &[&str]) -> Option<(usize, String)> {
    let kind = lines.get(1)?.split_once(ABOUT).filter(|(kind, _)| [NEW, GONE].contains(kind));
    let count = if kind.is_some() { 5 } else { 4 };
    let id = lines.get(count - 3)?.strip_prefix(ID)?;
    let name = lines.get(count - 1)?.strip_prefix("+++ b/").or(lines.get(count - 2)?.strip_prefix("--- a/"))?;
    let short = match kind {
        Some((kind, mode)) => format!("{DIFF}{name} {kind}{mode} {id}"),
        None => format!("{DIFF}{name} {id}"),
    };
    let (_, original) = back(&[&short])?;
    original.iter().eq(&lines[..count]).then_some((count, short))
}

fn is_ids(word: &str) -> bool {
    let is_id = |id: &str| id.len() >= 4 && id.bytes().all(|b| b.is_ascii_hexdigit());
    word.split_once("..").is_some_and(|(old, new)| is_id(old) && is_id(new))
}

fn is_mode(word: &str) -> bool {
    word.len() == 6 && word.bytes().all(|b| b.is_ascii_digit())
}

pub fn back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let rest = lines.first()?.strip_prefix(DIFF).filter(|rest| !rest.starts_with('-'))?;
    let (before, last) = rest.rsplit_once(' ')?;
    let (names, id) = if is_mode(last) { before.rsplit_once(' ')? } else { (before, last) };
    if !is_ids(id) {
        return None;
    }
    let id = &rest[names.len() + 1..];
    let kind = names.rsplit_once(' ').filter(|(_, mode)| is_mode(mode)).and_then(|(before, mode)| {
        [NEW, GONE]
            .into_iter()
            .find_map(|kind| Some((before.strip_suffix(kind.trim_end())?.strip_suffix(' ')?, kind, mode)))
    });
    let name = kind.map_or(names, |(name, ..)| name);
    let mut out = vec![format!("diff --git a/{name} b/{name}")];
    out.extend(kind.map(|(_, kind, mode)| format!("{kind}{ABOUT}{mode}")));
    let side = |letter, is_none| if is_none { NONE.into() } else { format!("{letter}/{name}") };
    let is = |wanted| kind.is_some_and(|(_, kind, _)| kind == wanted);
    out.extend([format!("{ID}{id}"), format!("--- {}", side('a', is(NEW))), format!("+++ {}", side('b', is(GONE)))]);
    Some((1, out))
}
