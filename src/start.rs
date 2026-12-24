//! Starts Claude Code for a person. A function that is on may leave out built-in tools and shorten the list of skills.

use crate::plan::{Function, Plan, Way};
use crate::run;
use crate::skills;
use crate::store::Store;
use crate::text::NAME;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// With one of these the person chooses the tools or brings a file that may do it, so nothing is left out.
const CHOSEN: [&str; 4] = ["--settings", "--tools", "--agent", "--agents"];
const LONGEST_SCRIPT: u64 = 1 << 16;

/// Becomes `claude` with the words of the person, byte for byte. What a switched-on start cannot do is told in a line.
pub fn claude(words: &[&[u8]]) -> Result<std::convert::Infallible, String> {
    if starts_us(b"claude") {
        return Err(format!("the `claude` on your search path starts {NAME} again. An alias does not do that"));
    }
    let mut more = Vec::new();
    match chosen() {
        Ok(None) => {}
        Ok(Some(function)) => {
            let (added, missing) = added(&function, words);
            for why in missing {
                tell(&format!("{} is on, but {why}", String::from_utf8_lossy(&function.id)));
            }
            more = added;
        }
        Err(why) => tell(&format!("Claude Code starts as always, because {why}")),
    }
    let more = more.iter().map(Vec::as_slice);
    let all: Vec<&[u8]> = [b"claude".as_slice()].into_iter().chain(more).chain(words.iter().copied()).collect();
    run::become_command(&all)
}

fn tell(line: &str) {
    run::write_all(2, format!("{NAME}: {line}.\n").as_bytes());
}

/// The start that is on. Its plan holds all its words, so no file has to be as it was when the plan was made.
fn chosen() -> Result<Option<Function>, String> {
    let store = Store::open()?;
    if store.is_off() || !store.root.join("plan").exists() {
        return Ok(None);
    }
    let plan = store.current_plan().and_then(|name| store.plan(&name));
    let Plan { functions, .. } = plan.ok_or(format!("the kept choices are broken. `{NAME} renew` makes them again"))?;
    Ok(functions.into_iter().find(|f| f.way == Way::Start))
}

/// The words that stand before those of the person, and what cannot be done. Each word has a `=`, so it swallows no other.
fn added(function: &Function, words: &[&[u8]]) -> (Vec<Vec<u8>>, Vec<String>) {
    let has = |option: &str| words.iter().any(|w| w.split(|b| *b == b'=').next() == Some(option.as_bytes()));
    if let Some(option) = CHOSEN.iter().find(|option| has(option)) {
        return (Vec::new(), vec![format!("nothing is left out, because you chose {option}")]);
    }
    let (mut all, mut missing) = (Vec::new(), Vec::new());
    if !function.skills_by_name.is_empty() {
        let list = match has("--add-dir") {
            true => Err("you chose --add-dir".into()),
            false => skills::by_name(&function.skills_by_name),
        };
        match list {
            Ok(word) => all.push(word),
            Err(why) => missing.push(format!("the list of skills stays long, because {why}")),
        }
    }
    match tools(function, words) {
        Some(word) => all.push(word),
        None => missing.push("every tool stays, because you named each of them".into()),
    }
    (all, missing)
}

fn tools(function: &Function, words: &[&[u8]]) -> Option<Vec<u8>> {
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

    fn all_added(keeps: &str, words: &[&str]) -> String {
        let plan = format!(
            "choice-plan\t1\ntable\tinvented\nfunction\ta.b\tstart\t1\nwithout\tWorkflow\tAgent\n{keeps}file\t/a\t1\t1\t1\t1\nend\t1\n"
        );
        let plan = crate::plan::parse(plan.as_bytes()).unwrap();
        let words: Vec<&[u8]> = words.iter().map(|word| word.as_bytes()).collect();
        String::from_utf8(added(&plan.functions[0], &words).0.join(&b'|')).unwrap()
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
            assert_eq!(all_added("", words), want, "{words:?}");
        }
        let few = "keeps\tBash\tRead\n";
        assert_eq!(all_added(few, &["-p", "x"]), "--tools=Bash,Read");
        assert_eq!(all_added(few, &["--allowedTools", "Agent"]), "--tools=Bash,Read,Agent");
        for chosen in ["--tools", "--tools=default", "--settings", "--settings=x.json", "--agents", "--agent"] {
            assert_eq!(all_added("", &["-p", chosen]) + &all_added(few, &[chosen]), "", "{chosen}");
        }
    }
}
