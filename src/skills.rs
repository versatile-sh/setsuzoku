//! Lists built-in skills of Claude Code by their name only, except those that the person has a say in.

use crate::text::{Doing, Result};
use serde_json::Value;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const KEY: &str = "skillOverrides";

/// The settings that list these skills by name, or the reason why the list stays as it is.
pub fn by_name(skills: &[Vec<u8>]) -> Result<Vec<u8>> {
    let mut left: Vec<String> = skills.iter().map(|s| String::from_utf8_lossy(s).into_owned()).collect();
    for folder in folders()? {
        for file in ["settings.json", "settings.local.json"] {
            let theirs = overrides(&folder.join(file))?;
            left.retain(|skill| !theirs.contains(skill));
        }
        left.retain(|skill| !is_theirs(&folder, skill));
    }
    if left.is_empty() {
        return Err("you decided about each of them yourself".into());
    }
    let lines: Vec<String> =
        left.iter().map(|skill| format!("{}:\"name-only\"", Value::from(skill.as_str()))).collect();
    Ok(format!("--settings={{\"{KEY}\":{{{}}}}}", lines.join(",")).into_bytes())
}

/// The folder of the person, and those of this project and of every folder above it.
fn folders() -> Result<Vec<PathBuf>> {
    let here = std::env::current_dir().doing("this folder cannot be read")?;
    let above = here.ancestors().map(|folder| folder.join(".claude"));
    Ok([crate::claude::settings_folder()].into_iter().chain(above).collect())
}

/// The skills that a settings file names, whatever it says about them.
fn overrides(file: &Path) -> Result<Vec<String>> {
    let text = match std::fs::read(file) {
        Ok(text) => text,
        Err(why) if matches!(why.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return Ok(Vec::new()),
        Err(why) => return Err(format!("{} cannot be read: {why}", file.display())),
    };
    let settings: Value = serde_json::from_slice(&text).doing(file.display())?;
    match (settings.is_object(), &settings[KEY]) {
        (true, Value::Null) => Ok(Vec::new()),
        (true, Value::Object(theirs)) => Ok(theirs.keys().cloned().collect()),
        _ => Err(format!("{} has a form that this program does not know", file.display())),
    }
}

/// Whether the person has a skill or a command of this name, which would lose its description.
fn is_theirs(folder: &Path, skill: &str) -> bool {
    let command = folder.join("commands").join(format!("{skill}.md"));
    [folder.join("skills").join(skill), command].iter().any(|place| place.symlink_metadata().is_ok())
}
