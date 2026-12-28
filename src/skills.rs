//! Lists built-in skills of Claude Code by their name only, except those that the person has a say in. And tells the
//! person the measured price of a skill that starts.

use crate::store::Store;
use crate::text::{Doing, Result, hash};
use serde_json::{Value, json};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const KEY: &str = "skillOverrides";

/// The skills with a measured price, as the hook of Claude Code asks for their names.
pub const TESTED: &str = "blast-radius|unslop|code-review-and-quality|security-and-hardening";

/// The name of a skill, the hash of its text in the test, and what the test found against plain Claude.
const PRICES: [(&str, &str, &str); 4] = [
    (
        "blast-radius",
        "4248d03e22365207d2e5f90c9542720f80a88a6b42fd542ef88dde3cf9f9223f",
        "with Claude Sonnet 5.6 a typical job cost 10.7% more with it, and every job was right without it, too. Plain \
         Claude is the better start.",
    ),
    (
        "unslop",
        "2b823fd069e031c1420180be8e0d4f5e2fd25bf2c428049e5c835c59a489b5e0",
        "with Claude Sonnet 5.6 a typical job cost 5.7% more with it, and about as many overused words were left as \
         without it. It took out more dashes and emoji, 94 of 100 against 79.",
    ),
    (
        "code-review-and-quality",
        "56a436f56ccc9863081f57ea779f7a8c5b043eab13c3031240d23582d849313d",
        "with Claude Haiku 5.5 a typical review cost 24.3% more with it and named no more of the planted defects. Other \
         models were not measured. Plain Claude is the better start.",
    ),
    (
        "security-and-hardening",
        "61eb8050566ffab5ab0f891c247cacae615f685b83f0d9e02283561761ea692b",
        "with Claude Sonnet 5.6 a typical job cost 36.6% more with it, and the finished service stopped 65 of 100 attacks \
         against 28 without it. With the sentence of +attacker it stopped 97 and cost 73.5% more.",
    ),
];

/// What the person hears when a skill with a measured price starts. Claude Code does not hand it to the model.
pub fn price(store: &Store, news: &Value) -> Option<Value> {
    if store.is_off() || !crate::sentence::tells_prices(store) {
        return None;
    }
    let skill = PRICES.iter().find(|skill| news["command_name"] == skill.0)?;
    std::env::set_current_dir(news["cwd"].as_str()?).ok()?;
    let place = |folder: PathBuf| std::fs::read(folder.join("skills").join(skill.0).join("SKILL.md")).ok();
    let text = folders().ok()?.into_iter().find_map(place)?;
    Some(json!({"systemMessage": found(skill, &text)}))
}

/// The result of the test, and whether it was made with this very text.
fn found((name, tested, result): &(&str, &str, &str), text: &[u8]) -> String {
    let same = if hash(text) == *tested { "" } else { " The test had another version of this skill." };
    format!("{name}: in our test {result}{same}")
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_text_that_differs_from_the_one_of_the_test_is_called_another_version() {
        let tested = hash(b"the text");
        let skill = ("one", tested.as_str(), "it cost 1% more.");
        assert_eq!(found(&skill, b"the text"), "one: in our test it cost 1% more.");
        assert!(found(&skill, b"the text\n").ends_with("another version of this skill."));
    }

    #[test]
    fn the_hook_asks_for_exactly_the_skills_that_have_a_price() {
        let names: Vec<&str> = PRICES.iter().map(|skill| skill.0).collect();
        assert_eq!(TESTED, names.join("|"));
    }
}
