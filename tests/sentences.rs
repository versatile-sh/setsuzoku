//! Sentences of ours that nobody has tested yet, and the measured price of a skill before it starts. All of it is off.

mod common;

use common::Home;
use serde_json::{Value, json};

const UNTESTED: &str = "nobody has tested it in whole jobs";
const PRICES: &str = "skill-prices: it tells you what four skills cost in our test, and Claude reads nothing of it";

fn prompt(home: &Home, words: &str) -> String {
    home.hook("prompt", &json!({"session_id": "one", "prompt": words}).to_string())
}

fn starts(home: &Home, skill: &str) -> String {
    let news = json!({"session_id": "one", "cwd": home.path("work"), "expansion_type": "slash_command",
        "command_name": skill, "command_args": "", "prompt": format!("/{skill}")});
    home.hook("skill", &news.to_string())
}

fn hooks(home: &Home) -> Value {
    let settings = std::fs::read(home.path("home/.claude/settings.json")).unwrap();
    serde_json::from_slice::<Value>(&settings).unwrap()["hooks"].clone()
}

#[test]
fn a_sentence_is_off_says_what_is_known_and_stays_short() {
    for (name, price, must) in [
        (
            "holes",
            "a job costs 72% more",
            &["Repair", "do not only report", "whose it is", "size", "how often", "one test"][..],
        ),
        ("defects", UNTESTED, &["Only defects", "input", "wrong result", "wants it so", "style"]),
        ("decided", UNTESTED, &["I decided", "reason", "checked", "Leave out", "did not accept"]),
    ] {
        let home = Home::new();
        let marked = format!("Do it. +{name}");
        assert_eq!(prompt(&home, &marked), "", "{name} is off until a person says yes");
        assert!(home.refused(&["accept", &format!("{name}: it is cheaper")]).contains(price));
        let said = home.say(&["accept", &format!("{name}: {price}")]);
        assert_eq!(said.contains("In our test"), price != UNTESTED, "{said}");
        let answer: Value = serde_json::from_str(&prompt(&home, &marked)).unwrap();
        let words = answer["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
        assert!(words.len() <= 240, "{name} has {} letters", words.len());
        for part in must {
            assert!(words.contains(part), "{name} does not say {part:?}: {words}");
        }
        for other in ["attacker", "holes", "defects", "decided"].iter().filter(|other| **other != name) {
            assert_eq!(prompt(&home, &format!("Do it. +{other}")), "", "{name} switched {other} on");
        }
        home.say(&["accept", "--not", name]);
        assert_eq!(prompt(&home, &marked), "");
    }
}

#[test]
fn the_price_of_a_skill_goes_to_the_person_and_never_to_claude() {
    let home = Home::new();
    home.write("home/.claude/skills/unslop/SKILL.md", "another text");
    assert_eq!(starts(&home, "unslop"), "", "off until a person says yes");
    home.say(&["accept", PRICES]);
    let answer: Value = serde_json::from_str(&starts(&home, "unslop")).unwrap();
    let keys: Vec<_> = answer.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["systemMessage"], "nothing blocks the skill, and nothing goes to Claude");
    home.say(&["off"]);
    assert_eq!(starts(&home, "unslop"), "");
    home.say(&["on"]);
    home.say(&["accept", "--not", "skill-prices"]);
    assert_eq!(starts(&home, "unslop"), "");
}

#[test]
fn each_price_is_the_one_of_the_skill_and_not_of_the_sentence_beside_it() {
    let home = Home::new();
    home.say(&["accept", PRICES]);
    for (skill, price, found) in [
        ("blast-radius", "10.7% more", "every job was right without it, too"),
        ("unslop", "5.7% more", "as many overused words"),
        ("code-review-and-quality", "24.3% more", "Claude Haiku 5.5"),
        ("security-and-hardening", "36.6% more", "65 of 100 attacks"),
    ] {
        home.write(&format!("home/.claude/skills/{skill}/SKILL.md"), "x");
        let said = starts(&home, skill);
        assert!(said.contains(price) && said.contains(found), "{said}");
        assert!(said.contains("another version"), "the text here is not the one of the test: {said}");
    }
}

#[test]
fn a_skill_that_is_not_known_or_not_here_gets_no_word() {
    let home = Home::new();
    home.say(&["accept", PRICES]);
    assert_eq!(starts(&home, "unslop"), "", "no file of this name");
    home.write("home/.claude/skills/mine/SKILL.md", "x");
    for name in ["mine", "", "../skills/mine", "a-plugin:unslop"] {
        assert_eq!(starts(&home, name), "", "{name}");
    }
    home.write("work/.claude/skills/unslop/SKILL.md", "x");
    assert!(starts(&home, "unslop").contains("5.7% more"), "a skill of the project counts, too");
    assert_eq!(home.hook("skill", "no news"), "");
}

#[test]
fn each_optional_hook_is_there_only_while_something_needs_it() {
    let home = Home::new();
    home.say(&["accept", PRICES]);
    home.say(&["setup", "--yes"]);
    let first = hooks(&home);
    assert!(first["UserPromptSubmit"].is_null(), "{first}");
    assert_eq!(first["UserPromptExpansion"][0]["hooks"][0]["args"], json!(["hook", "skill"]));
    let names = "blast-radius|unslop|code-review-and-quality|security-and-hardening";
    assert_eq!(first["UserPromptExpansion"][0]["matcher"], names);

    home.say(&["accept", "holes: a job costs 72% more"]);
    let both = hooks(&home);
    assert!(both["UserPromptSubmit"].is_array() && both["UserPromptExpansion"].is_array(), "{both}");
    home.say(&["accept", "--not", "skill-prices"]);
    let last = hooks(&home);
    assert!(last["UserPromptSubmit"].is_array() && last["UserPromptExpansion"].is_null(), "{last}");
    home.say(&["removal", "--yes"]);
    assert!(!home.path("home/.claude/settings.json").exists());
}
