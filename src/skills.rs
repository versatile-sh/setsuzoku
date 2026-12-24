//! Lists built-in skills of Claude Code by their name only, except those that the person has a say in.

use serde_json::Value;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const KEY: &str = "skillOverrides";

/// The settings that list these skills by name, or nothing when a file of the person cannot be read.
pub fn by_name(skills: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut left: Vec<String> = skills.iter().map(|s| String::from_utf8(s.clone()).ok()).collect::<Option<_>>()?;
    for folder in folders()? {
        for file in ["settings.json", "settings.local.json"] {
            let theirs = overrides(&folder.join(file))?;
            left.retain(|skill| !theirs.contains(skill));
        }
        left.retain(|skill| !is_theirs(&folder, skill));
    }
    if left.is_empty() {
        return None;
    }
    let lines: Vec<String> =
        left.iter().map(|skill| format!("{}:\"name-only\"", Value::from(skill.as_str()))).collect();
    Some(format!("--settings={{\"{KEY}\":{{{}}}}}", lines.join(",")).into_bytes())
}

/// The folder of the person, and those of this project and of every folder above it.
fn folders() -> Option<Vec<PathBuf>> {
    let here = std::env::current_dir().ok()?;
    let above = here.ancestors().map(|folder| folder.join(".claude"));
    Some([crate::claude::settings_folder()].into_iter().chain(above).collect())
}

/// The skills that a settings file names, whatever it says about them.
fn overrides(file: &Path) -> Option<Vec<String>> {
    let text = match std::fs::read(file) {
        Ok(text) => text,
        Err(why) if matches!(why.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return Some(Vec::new()),
        Err(_) => return None,
    };
    let settings: Value = serde_json::from_slice(&text).ok()?;
    match settings.as_object()?.get(KEY) {
        None => Some(Vec::new()),
        Some(theirs) => Some(theirs.as_object()?.keys().cloned().collect()),
    }
}

/// Whether the person has a skill or a command of this name, which would lose its description.
fn is_theirs(folder: &Path, skill: &str) -> bool {
    let command = folder.join("commands").join(format!("{skill}.md"));
    [folder.join("skills").join(skill), command].iter().any(|place| place.symlink_metadata().is_ok())
}
