//! Starts Claude Code for a person. A function that is on may leave out built-in tools, and nothing else changes.

use crate::plan::{Function, Way};
use crate::run;
use crate::store::Store;
use crate::text::NAME;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// With one of these the person chooses the tools or brings a file that may do it, so nothing is added.
const CHOSEN: [&[u8]; 4] = [b"--settings", b"--tools", b"--agent", b"--agents"];
const LONGEST_SCRIPT: u64 = 1 << 16;

/// Becomes `claude` with the words of the person, byte for byte.
pub fn claude(words: &[&[u8]]) -> Result<std::convert::Infallible, String> {
    if starts_us(b"claude") {
        return Err(format!("the `claude` on your search path starts {NAME} again. An alias does not do that"));
    }
    let option = chosen().and_then(|function| option(&function, words));
    let more = option.as_deref();
    let all: Vec<&[u8]> = [b"claude".as_slice()].into_iter().chain(more).chain(words.iter().copied()).collect();
    run::become_command(&all)
}

fn chosen() -> Option<Function> {
    let store = Store::open().ok()?;
    let plan = store.plan(&store.current_plan()?)?;
    plan.functions.into_iter().find(|f| f.way == Way::Start).filter(run::unchanged)
}

/// The one word that takes tools away, or nothing when none goes. As one word it can never swallow the next one.
fn option(function: &Function, words: &[&[u8]]) -> Option<Vec<u8>> {
    let name = |word: &&[u8]| word.split(|b| *b == b'=').next().unwrap_or_default().to_vec();
    if words.iter().any(|word| CHOSEN.contains(&name(word).as_slice())) {
        return None;
    }
    let (named, gone): (Vec<_>, Vec<_>) =
        function.without.iter().cloned().partition(|tool| words.iter().any(|word| names(word, tool)));
    if gone.is_empty() {
        return None;
    }
    let (start, tools) = match function.keeps.is_empty() {
        true => (&b"--disallowedTools="[..], gone),
        false => (&b"--tools="[..], function.keeps.iter().cloned().chain(named).collect()),
    };
    Some([start, &tools.join(&b","[..])].concat())
}

/// Whether the name of a tool stands in a word as a whole. `User-Agent` does not name the tool `Agent`.
fn names(word: &[u8], tool: &[u8]) -> bool {
    let joined = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_alphanumeric() || b"_-".contains(b));
    word.windows(tool.len())
        .enumerate()
        .filter(|(_, part)| *part == tool)
        .any(|(at, _)| !joined(at.checked_sub(1).and_then(|i| word.get(i))) && !joined(word.get(at + tool.len())))
}

/// Whether a program is a small script that names this one. Starting it would never end.
fn starts_us(program: &[u8]) -> bool {
    let Some(path) = run::find(program) else { return false };
    let path = OsStr::from_bytes(&path);
    let small = std::fs::metadata(path).is_ok_and(|about| about.is_file() && about.len() < LONGEST_SCRIPT);
    small && std::fs::read(path).is_ok_and(|text| text.windows(NAME.len()).any(|part| part == NAME.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn added(keeps: &str, words: &[&str]) -> String {
        let plan = format!(
            "choice-plan\t1\ntable\tinvented\nfunction\ta.b\tstart\t1\nwithout\tWorkflow\tAgent\n{keeps}file\t/a\t1\t1\t1\t1\nend\t1\n"
        );
        let plan = crate::plan::parse(plan.as_bytes()).unwrap();
        let words: Vec<&[u8]> = words.iter().map(|word| word.as_bytes()).collect();
        String::from_utf8(option(&plan.functions[0], &words).unwrap_or_default()).unwrap()
    }

    #[test]
    fn a_tool_that_the_person_names_stays() {
        let all = "--disallowedTools=Workflow,Agent";
        for (words, want) in [
            (&[][..], all),
            (&["-p", "fix the bug", "--model", "x", "--toolset", "--continue"], all),
            (&["-p", "send a User-Agent, and repair the workflow of the Agents"], all),
            (&["--allowedTools", "Bash,Workflow"], "--disallowedTools=Agent"),
            (&["--allowed-tools=Read Agent(Explore)"], "--disallowedTools=Workflow"),
            (&["Use the tool Workflow."], "--disallowedTools=Agent"),
            (&["Workflow", "Agent"], ""),
        ] {
            assert_eq!(added("", words), want, "{words:?}");
        }
        let few = "keeps\tBash\tRead\n";
        assert_eq!(added(few, &["-p", "x"]), "--tools=Bash,Read");
        assert_eq!(added(few, &["--allowedTools", "Agent"]), "--tools=Bash,Read,Agent");
        for chosen in ["--tools", "--tools=default", "--settings", "--settings=x.json", "--agents", "--agent"] {
            assert_eq!(added("", &["-p", chosen]) + &added(few, &[chosen]), "", "{chosen}");
        }
    }
}
