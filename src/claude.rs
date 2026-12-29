//! Everything that knows Claude Code: its hooks and its settings file.

use crate::store::Store;
use crate::text::{Doing, NAME, Result, hash, write_whole};
use crate::{map, plan, run, sentence, shell, skills};
use serde_json::{Map, Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};

/// The event of Claude Code, the name of our hook, and the tools of Claude that it looks at.
const EVENTS: [(&str, &str, &str); 4] =
    [("PostToolUse", "after", "Bash"), ("SessionStart", "start", ""), OPTIONAL[0], OPTIONAL[1]];

/// These are there only while something needs them.
const OPTIONAL: [(&str, &str, &str); 2] =
    [("UserPromptSubmit", "prompt", ""), ("UserPromptExpansion", "skill", skills::TESTED)];

/// A command that took longer than this does not run a second time inside a tool.
const LONGEST_AGAIN_MS: u64 = 1000;

/// Answers a hook. Every problem ends in silence, and then Claude Code goes on as if there were no hook.
pub fn hook(which: &str) {
    let mut input = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input);
    let Ok(store) = Store::open() else { return };
    let Ok(news) = serde_json::from_slice::<Value>(&input) else { return };
    let answer = match which {
        "after" => after(&store, &news).map(|a| a.to_string().into_bytes()),
        "start" => start(&store, &news, &input),
        "prompt" => sentence::prompt(&store, &news).map(|a| a.to_string().into_bytes()),
        "skill" => skills::price(&store, &news).map(|a| a.to_string().into_bytes()),
        _ => None,
    };
    if let Some(answer) = answer {
        run::write_all(1, &answer);
    }
}

/// Answers a hook of the plugin, unless the settings hold the hooks of `setup` too. Then those answer alone.
pub fn hook_of_plugin(which: &str) {
    let set_up = load(&settings_folder().join("settings.json")).is_ok_and(|(_, settings)| {
        let entries = settings["hooks"]["SessionStart"].as_array();
        entries.into_iter().flatten().filter(|entry| ours(entry)).any(|entry| {
            let commands = entry["hooks"].as_array().into_iter().flatten().filter_map(|hook| hook["command"].as_str());
            commands.map(Path::new).any(|program| program.file_name() == Some(NAME.as_ref()) && program.is_file())
        })
    });
    if !set_up {
        hook(which);
        if which == "start" {
            tell_once();
        }
    }
}

/// The plugin has no other place that names the one command. The person reads it once, Claude does not, and nothing is
/// downloaded here.
fn tell_once() {
    let Ok(store) = Store::open() else { return };
    let told = store.root.join("told");
    let is_new = store.manifests().is_empty() && store.log().is_empty() && store.refused().is_empty();
    if is_new && !told.exists() && write_whole(&told, b"").is_ok() {
        let words = format!("{NAME}: nothing is on yet. Let Claude run this once to set it up: {NAME} start");
        run::write_all(1, json!({"systemMessage": words}).to_string().as_bytes());
    }
}

/// Fixes the plan of a session at its start. Then the one session function speaks, and the tool with a map.
fn start(store: &Store, news: &Value, input: &[u8]) -> Option<Vec<u8>> {
    let plan = store.plan(&store.pin(news["session_id"].as_str()?)?)?;
    let function = plan::at_start(&plan).filter(|f| run::unchanged(f));
    let first = function.and_then(|f| run::at_start(f, input));
    match (first, map::start(store, news, &plan)) {
        (Some(first), Some(second)) => Some(both(&first, &second)),
        (first, second) => first.or(second.map(String::into_bytes)),
    }
}

/// One answer of a hook with the words of two. A tool speaks in plain text or in the JSON of Claude Code.
fn both(first: &[u8], second: &str) -> Vec<u8> {
    let Ok(Value::Object(mut answer)) = serde_json::from_slice(first) else {
        return [first.trim_ascii_end(), b"\n\n", second.as_bytes()].concat();
    };
    let said = answer.get("hookSpecificOutput").and_then(|own| own["additionalContext"].as_str());
    let words = said.map_or(second.into(), |said| format!("{said}\n\n{second}"));
    let own = json!({"hookEventName": "SessionStart", "additionalContext": words});
    answer.insert("hookSpecificOutput".into(), own);
    Value::Object(answer).to_string().into_bytes()
}

/// Gives Claude the shorter text in place of what a command printed. The command itself ran untouched, under the rules
/// of the user, so there is nothing to ask.
fn after(store: &Store, news: &Value) -> Option<Value> {
    if news["tool_name"] != "Bash" {
        return None;
    }
    let plan = store.plan(&store.pinned(news["session_id"].as_str()?)?)?;
    let line = news["tool_input"]["command"].as_str()?;
    let words = shell::simple(line).unwrap_or_default();
    let mut words: Vec<&[u8]> = words.iter().map(Vec::as_slice).collect();
    let function = match plan::decide(&plan, &words) {
        Some(place) => &plan.functions[place],
        None => {
            let function = plan::for_line(&plan, &words)?;
            words = vec![line.as_bytes()];
            function
        }
    };
    let response = &news["tool_response"];
    let output = response["stdout"].as_str().filter(|_| is_plain(response))?;
    let slow = news["duration_ms"].as_u64().is_some_and(|took| took > LONGEST_AGAIN_MS);
    if slow && function.way == plan::Way::Instead || !run::unchanged(function) {
        return None;
    }
    std::env::set_current_dir(news["cwd"].as_str()?).ok()?;
    let shorter = String::from_utf8(run::afterwards(function, &words, output.as_bytes())?).ok()?;
    let mut changed = response.clone();
    changed["stdout"] = shorter.into();
    Some(json!({"hookSpecificOutput": {"hookEventName": "PostToolUse", "updatedToolOutput": changed}}))
}

/// Whether the command ended by itself and its whole output is here. A field that says anything else keeps the original.
fn is_plain(response: &Value) -> bool {
    let quiet = |value: &Value| matches!(value, Value::Null | Value::Bool(false)) || value == "";
    let known = ["stdout", "noOutputExpected"];
    response.as_object().is_some_and(|all| all.iter().all(|(name, v)| known.contains(&name.as_str()) || quiet(v)))
}

pub fn settings_folder() -> PathBuf {
    let own = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    own.unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".claude"))
}

/// A change of the settings that was not made yet.
pub struct Change {
    pub path: PathBuf,
    /// What the file holds now, or nothing when there is no file.
    pub now: Option<Vec<u8>>,
    /// What it will hold, or nothing when it goes away.
    pub then: Option<Vec<u8>>,
    pub notes: Vec<String>,
}

fn load(path: &Path) -> Result<(Option<Vec<u8>>, Value)> {
    let now = match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let empty = now.as_ref().is_none_or(|b| b.trim_ascii().is_empty());
    let settings = if empty {
        json!({})
    } else {
        serde_json::from_slice(now.as_deref().unwrap_or_default()).doing(path.display())?
    };
    if !settings.is_object() || !(settings["hooks"].is_null() || settings["hooks"].is_object()) {
        return Err(format!("{} has a form that this program does not know, so it stays as it is", path.display()));
    }
    Ok((now, settings))
}

fn ours(entry: &Value) -> bool {
    let all = entry["hooks"].as_array();
    all.into_iter().flatten().any(|h| {
        h["args"][0] == "hook" && EVENTS.iter().any(|(_, which, _)| h["args"][1] == *which) && {
            let command = h["command"].as_str().unwrap_or_default();
            Path::new(command).file_name() == Some(NAME.as_ref())
        }
    })
}

fn without_ours(settings: &mut Value) {
    let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    for (event, ..) in EVENTS {
        let Some(entries) = hooks.get_mut(event).and_then(Value::as_array_mut) else { continue };
        let before = entries.len();
        entries.retain(|e| !ours(e));
        if entries.is_empty() && before > 0 {
            hooks.shift_remove(event);
        }
    }
    if hooks.is_empty() {
        settings.as_object_mut().map(|s: &mut Map<String, Value>| s.shift_remove("hooks"));
    }
}

fn entry(own: &str, which: &str, tools: &str) -> Value {
    let hooks = json!([{"type": "command", "command": own, "args": ["hook", which], "timeout": 20}]);
    if tools.is_empty() { json!({"hooks": hooks}) } else { json!({"matcher": tools, "hooks": hooks}) }
}

fn own_path() -> Result<String> {
    let own = lasting(std::env::current_exe().doing("cannot find this program")?);
    Ok(own.to_str().ok_or("the path of this program is not plain text")?.into())
}

/// Homebrew keeps each version in a folder of its own and takes the old one away. Its folder `opt` always leads to the
/// one in use, so the settings name that one.
fn lasting(own: PathBuf) -> PathBuf {
    let words: Vec<_> = own.iter().collect();
    let Some(cellar) = words.iter().position(|word| *word == "Cellar") else { return own };
    let (before, after) = (&words[..cellar], &words[cellar + 1..]);
    let [formula, _version, rest @ ..] = after else { return own };
    let kept: PathBuf = before.iter().copied().chain(["opt".as_ref(), *formula]).chain(rest.iter().copied()).collect();
    if kept.canonicalize().is_ok_and(|real| real == own) { kept } else { own }
}

fn add(settings: &mut Value, path: &Path, event: &str, entry: Value) -> Result<()> {
    match &mut settings["hooks"][event] {
        Value::Array(entries) => entries.push(entry),
        none @ Value::Null => *none = json!([entry]),
        _ => return Err(format!("{}: hooks.{event} is not a list, so it stays as it is", path.display())),
    }
    Ok(())
}

/// An optional hook is there only while something needs it. This adds or takes them in a setup that is there, and says
/// what changed in the settings. Without a setup nothing is written.
pub fn follow(store: &Store, wanted: &[&str]) -> Result<String> {
    let path = settings_folder().join("settings.json");
    let (now, mut settings) = load(&path)?;
    let has = |event: &str| settings["hooks"][event].as_array().into_iter().flatten().any(ours);
    let wrong: Vec<_> = OPTIONAL.into_iter().filter(|(event, which, _)| has(event) != wanted.contains(which)).collect();
    if !has("SessionStart") || wrong.is_empty() {
        return Ok(String::new());
    }
    for (event, which, tools) in wrong {
        if wanted.contains(&which) {
            add(&mut settings, &path, event, entry(&own_path()?, which, tools))?;
        } else if let Some(hooks) = settings["hooks"].as_object_mut() {
            if let Some(entries) = hooks.get_mut(event).and_then(Value::as_array_mut) {
                entries.retain(|e| !ours(e));
            }
            if hooks.get(event).and_then(Value::as_array).is_some_and(Vec::is_empty) {
                hooks.shift_remove(event);
            }
        }
    }
    let change = Change { path, now, then: Some(print(&settings)?), notes: Vec::new() };
    let made = store.root.join("setup").join("made");
    let untouched =
        change.now.as_ref().is_some_and(|b| std::fs::read_to_string(&made).is_ok_and(|m| m.trim() == hash(b)));
    let then = change.then.as_deref().unwrap_or_default();
    if untouched {
        write_whole(&made, hash(then).as_bytes())?;
    }
    write_whole(&change.path, then)?;
    Ok(format!("{}\n{}", change.path.display(), change.show()))
}

fn print(settings: &Value) -> Result<Vec<u8>> {
    let mut text = serde_json::to_vec_pretty(settings).doing("cannot write the settings")?;
    text.push(b'\n');
    Ok(text)
}

/// What setting up would change.
pub fn setup(wanted: &[&str]) -> Result<Change> {
    let path = settings_folder().join("settings.json");
    let (now, mut settings) = load(&path)?;
    let own = own_path()?;
    without_ours(&mut settings);
    let mut notes = Vec::new();
    for entry in settings["hooks"]["PostToolUse"].as_array().into_iter().flatten() {
        let about = entry["matcher"].as_str().unwrap_or("*");
        if about == "*" || about.is_empty() || about.contains("Bash") {
            let command = entry["hooks"][0]["command"].as_str().unwrap_or("a hook");
            notes.push(format!(
                "another hook looks at the output of Bash too, and when two change it, only one of them counts: {command}"
            ));
        }
    }
    for (event, which, tools) in EVENTS {
        if wanted.contains(&which) || !OPTIONAL.iter().any(|o| o.1 == which) {
            add(&mut settings, &path, event, entry(&own, which, tools))?;
        }
    }
    let then = Some(print(&settings)?);
    Ok(Change { path, now, then, notes })
}

/// What taking the setup away would change. An untouched file gets its old bytes back.
pub fn removal(store: &Store) -> Result<Change> {
    let path = settings_folder().join("settings.json");
    let (now, mut settings) = load(&path)?;
    let kept = store.root.join("setup");
    let made = std::fs::read_to_string(kept.join("made")).unwrap_or_default();
    if now.as_ref().is_some_and(|b| hash(b) == made.trim()) {
        let then = std::fs::read(kept.join("before")).ok();
        return Ok(Change {
            path,
            now,
            then,
            notes: vec!["the file did not change since the setup, so it gets its old bytes back".into()],
        });
    }
    let same = settings.clone();
    without_ours(&mut settings);
    if settings == same {
        return Ok(Change { path, then: now.clone(), now, notes: Vec::new() });
    }
    let then = Some(print(&settings)?);
    Ok(Change { path, now, then, notes: vec!["the file changed since the setup, so only our hooks go away".into()] })
}

impl Change {
    pub fn is_nothing(&self) -> bool {
        self.now == self.then
    }

    /// The lines that go away and the lines that come.
    pub fn show(&self) -> String {
        let lines = |b: &Option<Vec<u8>>| {
            String::from_utf8_lossy(b.as_deref().unwrap_or_default()).lines().map(String::from).collect::<Vec<_>>()
        };
        let (old, new) = (lines(&self.now), lines(&self.then));
        let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
        let mut text = String::new();
        for line in &old[start..old.len() - end] {
            text += &format!("- {line}\n");
        }
        for line in &new[start..new.len() - end] {
            text += &format!("+ {line}\n");
        }
        text
    }

    /// Writes the change. A setup first keeps the old bytes.
    pub fn make(&self, store: &Store, setup: bool) -> Result<()> {
        let (current, _) = load(&self.path)?;
        if current != self.now {
            return Err("the settings changed in the meantime, so nothing was written".into());
        }
        let kept = store.root.join("setup");
        let made = std::fs::read_to_string(kept.join("made")).unwrap_or_default();
        let again = self.now.as_ref().is_some_and(|b| hash(b) == made.trim());
        if setup && again {
            write_whole(&kept.join("made"), hash(self.then.as_deref().unwrap_or_default()).as_bytes())?;
        } else if setup {
            let _ = std::fs::remove_dir_all(&kept);
            if let Some(now) = &self.now {
                write_whole(&kept.join("before"), now)?;
            }
            write_whole(&kept.join("made"), hash(self.then.as_deref().unwrap_or_default()).as_bytes())?;
        }
        match &self.then {
            Some(bytes) => write_whole(&self.path, bytes)?,
            None => std::fs::remove_file(&self.path).doing("cannot remove the settings that the setup made")?,
        }
        if !setup {
            let _ = std::fs::remove_dir_all(&kept);
        }
        Ok(())
    }
}
