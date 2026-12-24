//! The part that decides. It reads no file and starts no program.
//! Its rules are in `spec/README.md`, and a second program follows the same rules.

use crate::question;

/// How a function is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The tool runs in place of the command.
    Instead,
    /// The tool reads what the command printed.
    Filter,
    /// The tool speaks once, when a session starts.
    Session,
    /// The tool holds a map of the project for one kind of question.
    Question,
    /// The tool shortens a text that a person hands over. No plan holds one, because no command starts it.
    Paste,
}

/// The kinds of output that a filter can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Json,
    Html,
    Text,
    /// Only a person can say this, so no plan holds it.
    JavaScript,
}

/// A file as it was when the plan was made. Any difference makes the function unusable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub path: Vec<u8>,
    pub size: u64,
    pub modified: u64,
    pub changed: u64,
    pub inode: u64,
}

/// One switched-on function of an installed unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub id: Vec<u8>,
    pub way: Way,
    pub wait_ms: u64,
    pub command: Vec<Vec<u8>>,
    pub flags: Vec<Vec<u8>>,
    pub endings: Vec<Vec<u8>>,
    /// What a question of this kind says. See `question::fits`.
    pub phrases: Vec<Vec<u8>>,
    pub output: Option<(Kind, u64, u64)>,
    pub exits: Vec<u8>,
    pub stamps: Vec<Stamp>,
    pub env: Vec<(Vec<u8>, Vec<u8>)>,
    pub call: Vec<Vec<u8>>,
}

/// What a session works with: only functions that are on, installed and unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub table: Vec<u8>,
    pub functions: Vec<Function>,
}

const FIRST_LINE: &[u8] = b"choice-plan\t1";
const MOST_FUNCTIONS: usize = 256;

fn number(text: &[u8]) -> Option<u64> {
    if text.is_empty() || text.len() > 19 || !text.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(text.iter().fold(0, |sum, digit| sum * 10 + u64::from(digit - b'0')))
}

fn words(fields: &[&[u8]]) -> Option<Vec<Vec<u8>>> {
    let known = !fields.is_empty() && fields.iter().all(|f| !f.is_empty());
    known.then(|| fields.iter().map(|f| f.to_vec()).collect())
}

/// Reads a plan. Anything unexpected makes the whole plan unusable.
pub fn parse(text: &[u8]) -> Option<Plan> {
    let mut lines = text.strip_suffix(b"\n")?.split(|b| *b == b'\n');
    if lines.next()? != FIRST_LINE {
        return None;
    }
    let table = lines.next()?.strip_prefix(b"table\t")?;
    if table.is_empty() || table.contains(&b'\t') {
        return None;
    }
    let mut functions: Vec<Function> = Vec::new();
    while let Some(line) = lines.next() {
        let fields: Vec<&[u8]> = line.split(|b| *b == b'\t').collect();
        let rest = &fields[1..];
        if fields[0] == b"end" {
            let complete = rest.len() == 1 && number(rest[0])? == functions.len() as u64;
            let last = lines.next().is_none();
            let usable = functions.iter().all(is_whole);
            return (complete && last && usable).then(|| Plan { table: table.to_vec(), functions });
        }
        if fields[0] == b"function" {
            let [id, way, wait] = rest else { return None };
            if id.is_empty() || functions.len() == MOST_FUNCTIONS {
                return None;
            }
            functions.push(Function {
                id: id.to_vec(),
                way: match *way {
                    b"instead" => Way::Instead,
                    b"filter" => Way::Filter,
                    b"session" => Way::Session,
                    b"question" => Way::Question,
                    _ => return None,
                },
                wait_ms: number(wait)?,
                command: Vec::new(),
                flags: Vec::new(),
                endings: Vec::new(),
                phrases: Vec::new(),
                output: None,
                exits: Vec::new(),
                stamps: Vec::new(),
                env: Vec::new(),
                call: Vec::new(),
            });
            continue;
        }
        let function = functions.last_mut()?;
        match fields[0] {
            b"command" if function.command.is_empty() => function.command = words(rest)?,
            b"flags" if function.flags.is_empty() => function.flags = words(rest)?,
            b"endings" if function.endings.is_empty() => function.endings = words(rest)?,
            b"phrases" if function.phrases.is_empty() => function.phrases = words(rest)?,
            b"call" if function.call.is_empty() => function.call = words(rest)?,
            b"output" if function.output.is_none() => {
                let [kind, least, most] = rest else { return None };
                let kind = match *kind {
                    b"json" => Kind::Json,
                    b"html" => Kind::Html,
                    b"text" => Kind::Text,
                    _ => return None,
                };
                function.output = Some((kind, number(least)?, number(most)?));
            }
            b"exits" if function.exits.is_empty() && !rest.is_empty() => {
                for exit in rest {
                    function.exits.push(u8::try_from(number(exit)?).ok()?);
                }
            }
            b"file" => {
                let [path, size, modified, changed, inode] = rest else { return None };
                if path.first() != Some(&b'/') {
                    return None;
                }
                function.stamps.push(Stamp {
                    path: path.to_vec(),
                    size: number(size)?,
                    modified: number(modified)?,
                    changed: number(changed)?,
                    inode: number(inode)?,
                });
            }
            b"env" => {
                let [name, value] = rest else { return None };
                if name.is_empty() || name.contains(&b'=') {
                    return None;
                }
                function.env.push((name.to_vec(), value.to_vec()));
            }
            _ => return None,
        }
    }
    None
}

fn is_whole(function: &Function) -> bool {
    let shaped = match function.way {
        Way::Instead => !function.command.is_empty() && !function.exits.is_empty() && function.output.is_none(),
        Way::Filter => !function.command.is_empty() && function.output.is_some(),
        Way::Session => function.command.is_empty(),
        Way::Question => function.command.is_empty() && !function.phrases.is_empty(),
        Way::Paste => false,
    };
    let asks = function.way == Way::Question;
    shaped && function.call.is_empty() == asks && (asks || function.phrases.is_empty()) && !function.stamps.is_empty()
}

/// Whether a function was made for this command.
pub fn matches(function: &Function, command: &[&[u8]]) -> bool {
    let start = &function.command;
    if start.is_empty() || command.len() < start.len() {
        return false;
    }
    let (head, rest) = command.split_at(start.len());
    if !head.iter().zip(start).all(|(have, want)| have == want) {
        return false;
    }
    let is_flag = |word: &[u8]| word.first() == Some(&b'-');
    if !rest.iter().all(|word| !is_flag(word) || function.flags.iter().any(|f| f == word)) {
        return false;
    }
    let mut files = rest.iter().filter(|word| !is_flag(word));
    if function.endings.is_empty() {
        let one = function.call.iter().any(|word| word == b"{file}");
        return !one || (files.next().is_some() && files.next().is_none());
    }
    match (files.next(), files.next()) {
        (Some(file), None) => function.endings.iter().any(|ending| file.ends_with(ending)),
        _ => false,
    }
}

/// The one function made for this command, or nothing. Two that fit are as good as none.
pub fn decide(plan: &Plan, command: &[&[u8]]) -> Option<usize> {
    let mut found = None;
    for (place, function) in plan.functions.iter().enumerate() {
        if matches(function, command) {
            if found.is_some() {
                return None;
            }
            found = Some(place);
        }
    }
    found
}

/// The one function that speaks at the start of a session, or nothing.
pub fn at_start(plan: &Plan) -> Option<&Function> {
    let mut all = plan.functions.iter().filter(|f| f.way == Way::Session);
    match (all.next(), all.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}

/// The first function that was made for this question, or nothing.
pub fn asked<'a>(plan: &'a Plan, prompt: &str) -> Option<&'a Function> {
    plan.functions.iter().find(|f| f.way == Way::Question && question::fits(&f.phrases, prompt))
}

/// Whether an output has the kind and the size that a filter was measured with.
pub fn fits(function: &Function, output: &[u8]) -> bool {
    let Some((kind, least, most)) = function.output else { return false };
    let size = output.len() as u64;
    size >= least && size <= most && is_kind(kind, output)
}

/// Whether a text is what its kind promises. JavaScript is not read here, because the tool refuses what is broken.
pub fn is_kind(kind: Kind, output: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(output) else { return false };
    if text.contains('\0') {
        return false;
    }
    match kind {
        Kind::Text | Kind::JavaScript => true,
        Kind::Json => {
            let start = text.trim_start().as_bytes().first();
            matches!(start, Some(b'{' | b'[')) && serde_json::from_str::<serde::de::IgnoredAny>(text).is_ok()
        }
        Kind::Html => {
            let head: String = text.trim_start().chars().take(14).collect::<String>().to_ascii_lowercase();
            head.starts_with("<!doctype html") || head.starts_with("<html")
        }
    }
}

/// The file that the call of the tool names, or nothing when the call names none.
pub fn file<'a>(function: &Function, command: &[&'a [u8]]) -> Option<&'a [u8]> {
    let rest = command.iter().skip(function.command.len());
    let named = function.call.iter().any(|word| word == b"{file}");
    rest.copied().find(|word| named && word.first() != Some(&b'-'))
}

/// Puts the words of the command into the call of the tool.
pub fn fill(function: &Function, command: &[&[u8]]) -> Vec<Vec<u8>> {
    let mut call = Vec::new();
    for word in &function.call {
        match word.as_slice() {
            b"{command}" => call.extend(command.iter().map(|w| w.to_vec())),
            b"{rest}" => call.extend(command.iter().skip(function.command.len()).map(|w| w.to_vec())),
            b"{file}" => call.extend(file(function, command).map(<[u8]>::to_vec)),
            other => call.push(other.to_vec()),
        }
    }
    call
}
