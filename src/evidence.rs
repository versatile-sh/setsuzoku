//! Makes a table from `best.json`, the file in which ai-tool-bench says what is best for what, and why.
//! The rule for on and off is there and not here. This program only looks whether the row is about the installed version.

use crate::table::{Switch, Table};
use crate::text::{Doing, Result};
use crate::unit::Unit;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

const FORM: &str = "ai-tool-bench-best/1";

/// It holds names and states, never a command. Fields that are not listed here are for people.
#[derive(Deserialize)]
struct Best {
    schema: String,
    version: String,
    kind: String,
    from: String,
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    test: String,
    side: String,
    #[serde(default)]
    function: String,
    tool_hash: String,
    examples: u64,
    state: String,
    why: String,
}

/// Makes the table for these units from the file, or from the folder with results that holds it.
pub fn make_table(source: &Path, units: &[Unit]) -> Result<Table> {
    let place = if source.is_dir() { source.join("best.json") } else { source.to_path_buf() };
    let bytes = std::fs::read(&place).doing(format!("cannot read {}", place.display()))?;
    follow(&bytes, units).doing(place.display())
}

fn follow(bytes: &[u8], units: &[Unit]) -> Result<Table> {
    let best: Best = serde_json::from_slice(bytes).doing("this file is broken")?;
    if best.schema != FORM {
        return Err(format!("this file has the form {}, and {FORM} is needed", best.schema));
    }
    let invented = match best.kind.as_str() {
        "measured" => false,
        "invented" => true,
        other => return Err(format!("this file is broken: its kind is {other}")),
    };
    let mut choices = BTreeMap::new();
    for choice in &best.choices {
        if !["on", "off"].contains(&choice.state.as_str()) {
            return Err(format!("this file is broken: a state is {}", choice.state));
        }
        if choices.insert((choice.test.as_str(), choice.side.as_str()), choice).is_some() {
            return Err(format!("this file is broken: {} in {} stands there twice", choice.side, choice.test));
        }
    }
    let mut switches = Vec::new();
    for unit in units {
        for entry in &unit.functions {
            let measured = entry.measured.as_ref();
            let found = measured.and_then(|m| choices.get(&(m.test.as_str(), m.side.as_str())).copied());
            let (on, why) = match (measured, found) {
                (None, _) => (false, "no test has measured this call".to_string()),
                (Some(m), None) => (false, format!("there is no result yet of the test {}", m.test)),
                (_, Some(choice)) if choice.tool_hash != unit.source.hash => {
                    (false, format!("the test measured another version than {}", unit.version))
                }
                (_, Some(choice)) => (choice.state == "on" && !choice.function.is_empty(), choice.why.clone()),
            };
            switches.push(Switch {
                id: unit.id(entry),
                unit_version: unit.version.clone(),
                source: unit.source.hash.clone(),
                on,
                test: measured.map_or("-", |m| m.test.as_str()).into(),
                examples: found.map_or(0, |choice| choice.examples).to_string(),
                why,
            });
        }
    }
    switches.sort_by(|a, b| a.id.cmp(&b.id));
    let table = Table { version: best.version, invented, from: best.from, switches };
    Table::parse(&table.print()?)
}
