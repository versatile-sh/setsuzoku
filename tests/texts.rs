//! Every text of ours that a unit puts into the context of Claude has a ceiling in letters, so that it cannot grow unnoticed.

use std::path::Path;
use toml::{Table, Value};

/// The words of a map with every question, its longest question, and the words that ask it.
const CEILINGS: [(&str, usize, usize, usize); 1] = [("graphify", 326, 98, 86)];

#[test]
fn what_a_unit_says_to_claude_stays_short() {
    let units = Path::new(env!("CARGO_MANIFEST_DIR")).join("units");
    let mut seen = 0;
    for file in std::fs::read_dir(units).unwrap() {
        let unit: Table = std::fs::read_to_string(file.unwrap().path()).unwrap().parse().unwrap();
        let name = unit["unit"].as_str().unwrap();
        let functions = unit["function"].as_array().unwrap();
        assert!(functions.iter().all(|f| f.get("text").is_none()), "{name}: a text for a session needs a ceiling here");
        let Some(map) = unit.get("map") else { continue };
        let &(_, most_words, most_says, most_asks) =
            CEILINGS.iter().find(|one| one.0 == name).unwrap_or_else(|| panic!("{name}: its map needs a ceiling here"));
        let says: Vec<&str> = functions.iter().filter_map(|f| f.get("says").and_then(Value::as_str)).collect();
        let words = map["words"].as_str().unwrap().replace("{questions}", &says.join(", and "));
        let asks: Vec<&str> = map["asks"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert!(words.len() <= most_words, "{name}: {} letters at the start of a session: {words}", words.len());
        assert!(says.iter().all(|one| one.len() <= most_says), "{name}: a question is longer than {most_says}");
        assert!(asks.join(", ").len() <= most_asks, "{name}: the refusal names more than {most_asks} letters");
        seen += 1;
    }
    assert_eq!(seen, CEILINGS.len());
}
