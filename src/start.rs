//! Starts Claude Code for a person. A function that is on may leave out built-in tools, and nothing else changes.

use crate::plan::Way;
use crate::run;
use crate::store::Store;
use crate::text::NAME;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// With one of these the person chooses the tools or the settings, so nothing is added.
const CHOSEN: [&[u8]; 4] = [b"--settings", b"--tools", b"--agent", b"--agents"];
const LONGEST_SCRIPT: u64 = 1 << 16;

/// Becomes `claude` with the words of the person, byte for byte.
pub fn claude(words: &[&[u8]]) -> Result<std::convert::Infallible, String> {
    if starts_us(b"claude") {
        return Err(format!("the `claude` on your search path starts {NAME} again. An alias does not do that"));
    }
    let settings = settings(words);
    let mut all: Vec<&[u8]> = vec![b"claude"];
    if let Some(settings) = &settings {
        all.extend([b"--settings".as_slice(), settings]);
    }
    all.extend(words);
    run::become_command(&all)
}

/// The settings that leave the tools out, or nothing when no tool is left out.
fn settings(words: &[&[u8]]) -> Option<Vec<u8>> {
    let store = Store::open().ok()?;
    let plan = store.plan(&store.current_plan()?)?;
    let function = plan.functions.iter().find(|f| f.way == Way::Start).filter(|f| run::unchanged(f))?;
    let left_out: Vec<String> =
        left_out(&function.without, words).iter().map(|tool| String::from_utf8_lossy(tool).into()).collect();
    let settings = serde_json::json!({"permissions": {"deny": left_out}});
    (!left_out.is_empty()).then(|| settings.to_string().into_bytes())
}

/// The tools that the person does not name. A name counts anywhere in the words, in capital or small letters.
fn left_out<'a>(tools: &'a [Vec<u8>], words: &[&[u8]]) -> Vec<&'a [u8]> {
    let option = |word: &&[u8]| word.split(|b| *b == b'=').next().unwrap_or_default().to_vec();
    if words.iter().any(|word| CHOSEN.contains(&option(word).as_slice())) {
        return Vec::new();
    }
    let named =
        |tool: &[u8]| words.iter().any(|word| word.windows(tool.len()).any(|part| part.eq_ignore_ascii_case(tool)));
    tools.iter().map(Vec::as_slice).filter(|tool| !named(tool)).collect()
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

    #[test]
    fn a_tool_that_the_person_names_stays() {
        let tools = [b"Workflow".to_vec(), b"ScheduleWakeup".to_vec()];
        let left = |words: &[&str]| {
            let words: Vec<&[u8]> = words.iter().map(|word| word.as_bytes()).collect();
            left_out(&tools, &words).iter().map(|t| String::from_utf8_lossy(t).into_owned()).collect::<Vec<_>>()
        };
        let all = ["Workflow", "ScheduleWakeup"];
        assert_eq!(left(&[]), all);
        assert_eq!(left(&["-p", "fix the bug", "--model", "x", "--toolset", "--continue"]), all);
        assert_eq!(left(&["--allowedTools", "Bash,Workflow"]), ["ScheduleWakeup"]);
        assert_eq!(left(&["--allowed-tools=Read ScheduleWakeup"]), ["Workflow"]);
        assert_eq!(left(&["start a workflow for this"]), ["ScheduleWakeup"]);
        for chosen in ["--tools", "--tools=default", "--settings", "--settings=x.json", "--agents", "--agent"] {
            assert_eq!(left(&["-p", chosen]), [""; 0], "{chosen}");
        }
    }
}
