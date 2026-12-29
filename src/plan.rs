//! The part that decides. It reads no file and starts no program.
//! Its rules are in `spec/README.md`, and a second program follows the same rules.

use crate::log;

/// How a function is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The tool runs in place of the command.
    Instead,
    /// The tool reads what the command printed.
    Filter,
    /// The tool reads what a whole line of the shell printed, together with the line.
    Line,
    /// The tool speaks once, when a session starts.
    Session,
    /// The tool holds a map of the project for one kind of question.
    Question,
    /// Claude Code starts without some of its built-in tools.
    Start,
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
    /// Only for a text that is handed over, so no plan holds it either.
    Log,
}

/// When a text that came back counts as the original.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Same {
    /// Every byte, without the white space at the very end.
    Bytes,
    /// The same JSON in the same spelling and order. Only the white space outside of strings may differ.
    Json,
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

/// The most columns that a way writes in a table, and the way that takes wider ones where it is on.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WideTables {
    pub most_columns: usize,
    pub by: String,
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
    pub output: Option<(Kind, u64, u64)>,
    pub exits: Vec<u8>,
    pub stamps: Vec<Stamp>,
    pub env: Vec<(Vec<u8>, Vec<u8>)>,
    pub call: Vec<Vec<u8>>,
    /// Makes the original again from the short text alone. Where it does not, the original stays.
    pub back: Option<(Same, Vec<Vec<u8>>)>,
    /// A file whose text is what the function says at the start of a session, in place of a call.
    pub text: Option<Vec<u8>>,
    /// The built-in tools that a start leaves out.
    pub without: Vec<Vec<u8>>,
    /// When it is not empty, a start has only these built-in tools. `without` names the known ones that go.
    pub keeps: Vec<Vec<u8>>,
    /// Built-in skills that a start lists by name only, except those that the person has a say in.
    pub skills_by_name: Vec<Vec<u8>>,
    /// The answer keeps what the fields of a web page hold. No plan holds it, because it counts for pasted text only.
    pub form_fields: bool,
    /// The program writes addresses anew, so those of the page are put back. It counts for pasted text only.
    pub rewrites_addresses: bool,
    /// Where JSON goes that this program would write as a wider table. It counts for pasted text only.
    pub wide_tables: Option<WideTables>,
}

/// What a session works with: only functions that are on, installed and unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub table: Vec<u8>,
    pub functions: Vec<Function>,
}

const FIRST_LINE: &[u8] = b"choice-plan\t1";
/// The word of a call that stands for the line of the shell.
pub const LINE: &[u8] = b"{line}";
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
                    b"line" => Way::Line,
                    b"session" => Way::Session,
                    b"question" => Way::Question,
                    b"start" => Way::Start,
                    _ => return None,
                },
                wait_ms: number(wait)?,
                command: Vec::new(),
                flags: Vec::new(),
                endings: Vec::new(),
                output: None,
                exits: Vec::new(),
                stamps: Vec::new(),
                env: Vec::new(),
                call: Vec::new(),
                back: None,
                text: None,
                form_fields: false,
                rewrites_addresses: false,
                wide_tables: None,
                without: Vec::new(),
                keeps: Vec::new(),
                skills_by_name: Vec::new(),
            });
            continue;
        }
        let function = functions.last_mut()?;
        match fields[0] {
            b"command" if function.command.is_empty() => function.command = words(rest)?,
            b"flags" if function.flags.is_empty() => function.flags = words(rest)?,
            b"endings" if function.endings.is_empty() => function.endings = words(rest)?,
            b"call" if function.call.is_empty() => function.call = words(rest)?,
            b"back" if function.back.is_none() => {
                let (same, call) = rest.split_first()?;
                let same = match *same {
                    b"bytes" => Same::Bytes,
                    b"json" => Same::Json,
                    _ => return None,
                };
                function.back = Some((same, words(call)?));
            }
            b"keeps" if function.keeps.is_empty() => function.keeps = words(rest)?,
            b"skills" if function.skills_by_name.is_empty() => function.skills_by_name = words(rest)?,
            b"without" if function.without.is_empty() => function.without = words(rest)?,
            b"text" if function.text.is_none() => {
                let [path] = rest else { return None };
                function.text = Some(path.to_vec());
            }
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
        Way::Line => {
            let asks = function.call.iter().any(|word| word == LINE);
            function.command.is_empty() && function.output.is_some() && function.back.is_some() && asks
        }
        Way::Session => function.command.is_empty() && (function.text.is_none() || function.env.is_empty()),
        Way::Question => function.command.is_empty() && function.output.is_none() && function.env.is_empty(),
        Way::Start => {
            let nothing = function.output.is_none() && function.exits.is_empty() && function.env.is_empty();
            function.command.is_empty() && !function.without.is_empty() && nothing
        }
        Way::Paste => false,
    };
    let asks = function.way == Way::Question;
    let reads = matches!(function.way, Way::Filter | Way::Line);
    let starts = function.way == Way::Start;
    let speaks = function.way == Way::Session && function.text.is_some();
    let is_kept = |path: &Vec<u8>| speaks && function.stamps.iter().any(|stamp| stamp.path == *path);
    shaped
        && function.call.is_empty() == (asks || speaks || starts)
        && (starts || function.without.is_empty() && function.keeps.is_empty() && function.skills_by_name.is_empty())
        && function.back.as_ref().is_none_or(|(same, _)| reads && same.suits(function.output))
        && function.text.as_ref().is_none_or(is_kept)
        && !function.stamps.is_empty()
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
    only(plan, Way::Session)
}

/// The one function for what a line printed. It has no say where a function was made for the command.
pub fn for_line<'a>(plan: &'a Plan, command: &[&[u8]]) -> Option<&'a Function> {
    let has_own = plan.functions.iter().any(|function| matches(function, command));
    only(plan, Way::Line).filter(|_| !has_own)
}

fn only(plan: &Plan, way: Way) -> Option<&Function> {
    let mut all = plan.functions.iter().filter(|f| f.way == way);
    match (all.next(), all.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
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
        Kind::Log => log::is_log(text) && !is_kind(Kind::Json, output),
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

impl Same {
    /// JSON can only be compared where the original is JSON.
    pub fn suits(self, output: Option<(Kind, u64, u64)>) -> bool {
        self == Same::Bytes || matches!(output, Some((Kind::Json, ..)))
    }

    /// Whether `returned` holds everything that `original` holds.
    pub fn holds(self, original: &[u8], returned: &[u8]) -> bool {
        match self {
            Same::Bytes => original.trim_ascii_end() == returned.trim_ascii_end(),
            Same::Json => {
                is_kind(Kind::Json, original) && is_kind(Kind::Json, returned) && dense(original).eq(dense(returned))
            }
        }
    }
}

/// The bytes of a valid JSON text without the white space outside of its strings.
fn dense(json: &[u8]) -> impl Iterator<Item = u8> {
    let (mut inside, mut escaped) = (false, false);
    json.iter().copied().filter(move |byte| {
        let was_inside = inside;
        if escaped {
            escaped = false;
        } else if inside && *byte == b'\\' {
            escaped = true;
        } else if *byte == b'"' {
            inside = !inside;
        }
        was_inside || !matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
    })
}

/// The file that the call of the tool names, or nothing when the call names none.
pub fn file<'a>(function: &Function, command: &[&'a [u8]]) -> Option<&'a [u8]> {
    let rest = command.iter().skip(function.command.len());
    let named = function.call.iter().any(|word| word == b"{file}");
    rest.copied().find(|word| named && word.first() != Some(&b'-'))
}

/// Puts the words of the command into the call of the tool. A function for a line gets the line as its only word.
pub fn fill(function: &Function, command: &[&[u8]]) -> Vec<Vec<u8>> {
    let mut call = Vec::new();
    for word in &function.call {
        match word.as_slice() {
            LINE | b"{command}" => call.extend(command.iter().map(|w| w.to_vec())),
            b"{rest}" => call.extend(command.iter().skip(function.command.len()).map(|w| w.to_vec())),
            b"{file}" => call.extend(file(function, command).map(<[u8]>::to_vec)),
            other => call.push(other.to_vec()),
        }
    }
    call
}
