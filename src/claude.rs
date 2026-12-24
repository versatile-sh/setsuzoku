//! Everything that knows Claude Code: its two hooks and its settings file.

use crate::store::Store;
use crate::text::{Doing, Result, hash, write_whole};
use crate::{plan, run, shell};
use serde_json::{Map, Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};

const EVENTS: [(&str, &str); 2] = [("PreToolUse", "before"), ("SessionStart", "start")];

/// Answers a hook. Every problem ends in silence, and then Claude Code goes on as if there were no hook.
pub fn hook(which: &str) {
    let mut input = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input);
    let Ok(store) = Store::open() else { return };
    let Ok(news) = serde_json::from_slice::<Value>(&input) else { return };
    let answer = match which {
        "before" => before(&store, &news).map(|a| a.to_string().into_bytes()),
        "start" => start(&store, &news, &input),
        _ => None,
    };
    if let Some(answer) = answer {
        run::write_all(1, &answer);
    }
}

/// Fixes the plan of a session at its start, and lets the one start function speak.
fn start(store: &Store, news: &Value, input: &[u8]) -> Option<Vec<u8>> {
    let plan = store.plan(&store.pin(news["session_id"].as_str()?)?)?;
    let function = plan::at_start(&plan)?;
    run::unchanged(function).then(|| run::at_start(function, input)).flatten()
}

/// Puts the wrapper in front of a command that a function was made for. It never answers a question of permission.
fn before(store: &Store, news: &Value) -> Option<Value> {
    if news["tool_name"] != "Bash" {
        return None;
    }
    let name = store.pinned(news["session_id"].as_str()?)?;
    let plan = store.plan(&name)?;
    let command = news["tool_input"]["command"].as_str()?;
    let words = shell::simple(command)?;
    let words: Vec<&[u8]> = words.iter().map(Vec::as_slice).collect();
    plan::decide(&plan, &words)?;
    if !stays_within_the_rules(words[0], news) {
        return None;
    }
    let own = std::env::current_exe().ok()?;
    let mut changed = news["tool_input"].clone();
    changed["command"] = format!("{} run --plan {name} -- {command}", shell::quoted(own.to_str()?)).into();
    Some(json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "updatedInput": changed}}))
}

/// Whether the change of the command stays unseen by the rules of the user. Claude Code judges the changed command,
/// so a rule about the program would no longer count, and a command that needs no question would get one.
fn stays_within_the_rules(program: &[u8], news: &Value) -> bool {
    let Ok(program) = std::str::from_utf8(program) else { return false };
    let mut files =
        vec![PathBuf::from("/etc/claude-code/managed-settings.json"), settings_folder().join("settings.json")];
    let project = std::env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from);
    for folder in project.into_iter().chain(news["cwd"].as_str().map(PathBuf::from)) {
        files.extend(["settings.json", "settings.local.json"].map(|f| folder.join(".claude").join(f)));
    }
    if started_with_rules() {
        return false;
    }
    let mut free = news["permission_mode"] == "bypassPermissions";
    for file in files {
        let Ok(bytes) = std::fs::read(file) else { continue };
        let Ok(settings) = serde_json::from_slice::<Value>(&bytes) else { return false };
        let rules = |kind: &str| settings["permissions"][kind].as_array().cloned().unwrap_or_default();
        let limits = [rules("deny"), rules("ask")].concat();
        if limits.iter().filter_map(Value::as_str).any(|rule| names(rule, program)) {
            return false;
        }
        free |= rules("allow").iter().any(|rule| rule == "Bash" || rule == "Bash(*)");
    }
    free
}

/// Whether Claude Code got rules on its command line, which no hook is told about.
fn started_with_rules() -> bool {
    let line = std::fs::read(format!("/proc/{}/cmdline", std::os::unix::process::parent_id())).unwrap_or_default();
    let told = ["--disallowed", "--settings", "--managed-settings"];
    line.is_empty() || line.split(|b| *b == 0).any(|word| told.iter().any(|t| word.starts_with(t.as_bytes())))
}

fn names(rule: &str, program: &str) -> bool {
    let Some(rest) = rule.strip_prefix("Bash") else { return rule.starts_with('*') };
    let inside = rest.strip_prefix('(').unwrap_or("*");
    let first = inside.split([' ', ':', ')']).next().unwrap_or("*");
    first.contains('*') || first == program
}

fn settings_folder() -> PathBuf {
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
        h["args"][0] == "hook" && EVENTS.iter().any(|(_, which)| h["args"][1] == *which) && {
            let command = h["command"].as_str().unwrap_or_default();
            Path::new(command).file_name() == Some("ai-tool-select".as_ref())
        }
    })
}

fn without_ours(settings: &mut Value) {
    let Some(hooks) = settings["hooks"].as_object_mut() else { return };
    for (event, _) in EVENTS {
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

fn print(settings: &Value) -> Result<Vec<u8>> {
    let mut text = serde_json::to_vec_pretty(settings).doing("cannot write the settings")?;
    text.push(b'\n');
    Ok(text)
}

/// What setting up would change.
pub fn setup() -> Result<Change> {
    let path = settings_folder().join("settings.json");
    let (now, mut settings) = load(&path)?;
    let own = std::env::current_exe().doing("cannot find this program")?;
    let own = own.to_str().ok_or("the path of this program is not plain text")?;
    without_ours(&mut settings);
    let mut notes = Vec::new();
    for entry in settings["hooks"]["PreToolUse"].as_array().into_iter().flatten() {
        let about = entry["matcher"].as_str().unwrap_or("*");
        if about == "*" || about.is_empty() || about.contains("Bash") {
            let command = entry["hooks"][0]["command"].as_str().unwrap_or("a hook");
            notes.push(format!(
                "another hook looks at Bash commands too, and two that change one command disturb each other: {command}"
            ));
        }
    }
    for (event, which) in EVENTS {
        let mut entry = json!({"hooks": [{"type": "command", "command": own, "args": ["hook", which], "timeout": 20}]});
        if event == "PreToolUse" {
            entry = json!({"matcher": "Bash", "hooks": entry["hooks"]});
        }
        match &mut settings["hooks"][event] {
            Value::Array(entries) => entries.push(entry),
            none @ Value::Null => *none = json!([entry]),
            _ => return Err(format!("{}: hooks.{event} is not a list, so it stays as it is", path.display())),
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
    Ok(Change {
        path,
        now,
        then,
        notes: vec!["the file changed since the setup, so only the two hooks go away".into()],
    })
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
