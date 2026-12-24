//! Makes a table from the published results of ai-tool-bench. The rule is in `docs/DESIGN.md`, and nobody edits a table by hand.

use crate::table::{Switch, Table};
use crate::text::{Doing, Result, hash};
use crate::unit::{Entry, Measured, Unit};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// A result needs at least this many examples that do not resemble each other.
const FEWEST_EXAMPLES: u64 = 6;

type Results = BTreeMap<String, Value>;

/// Judges every function of the units with the results of one release.
pub fn make_table(results: &Path, units: &[Unit], version: &str, from: &str) -> Result<Table> {
    let (results, all) = read(results)?;
    let mut switches = Vec::new();
    for unit in units {
        for entry in &unit.functions {
            let judged = judge(unit, entry, &results);
            let test = entry.measured.as_ref().map_or("-", |m| m.test.as_str());
            switches.push(Switch {
                id: unit.id(entry),
                unit_version: unit.version.clone(),
                source: unit.source.hash.clone(),
                on: judged.is_ok(),
                test: test.into(),
                examples: examples(entry, &results),
                why: judged.unwrap_or_else(|why| why),
            });
        }
    }
    switches.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(Table { version: version.into(), invented: false, from: format!("{from}, results sha256 {all}"), switches })
}

fn read(folder: &Path) -> Result<(Results, String)> {
    let files = std::fs::read_dir(folder).doing(format!("cannot read {}", folder.display()))?;
    let mut names: Vec<_> =
        files.flatten().map(|f| f.path()).filter(|p| p.extension() == Some("json".as_ref())).collect();
    names.sort();
    let (mut results, mut sums) = (Results::new(), String::new());
    for path in names {
        let bytes = std::fs::read(&path).doing(path.display())?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        sums += &format!("{}  {name}\n", hash(&bytes));
        let result: Value = serde_json::from_slice(&bytes).doing(path.display())?;
        if result["id"].is_string() {
            results.insert(name, result);
        }
    }
    if results.is_empty() {
        return Err(format!("{} holds no result of ai-tool-bench", folder.display()));
    }
    Ok((results, hash(sums.as_bytes())))
}

/// Gives the sentence for "on", or as an error the first reason against it.
fn judge(unit: &Unit, entry: &Entry, results: &Results) -> std::result::Result<String, String> {
    let measured = entry.measured.as_ref().ok_or("no test has measured this call")?;
    let first = prove(unit, measured, results)?;
    let result = &results[&measured.test];
    if !asks_a_model(result) {
        return Err(format!("only a candidate: {first}, but no model was asked whether a job still succeeds"));
    }
    let again = measured.confirmed_in.as_ref().ok_or(format!(
        "only a candidate: {first}, but it is not confirmed with jobs that were not used for this choice"
    ))?;
    let second = Measured { test: again.clone(), confirmed_in: None, ..measured.clone() };
    let confirmed = prove(unit, &second, results).map_err(|why| format!("not confirmed: {why}"))?;
    let other = &results[again];
    if !asks_a_model(other) {
        return Err("not confirmed: the second test asked no model".into());
    }
    if let Some(shared) = families(result).intersection(&families(other)).next() {
        return Err(format!("not confirmed: both tests use {shared}, so the second one is not new evidence"));
    }
    Ok(format!("{first}; confirmed with new jobs: {confirmed}"))
}

/// Whether one test proves a saving with quality held, against no tool and against the simplest other way.
fn prove(unit: &Unit, measured: &Measured, results: &Results) -> std::result::Result<String, String> {
    let result = results.get(&measured.test).ok_or(format!("the test {} is not in this release", measured.test))?;
    let input = &result["inputs"][&measured.input];
    let version = input["sha256"].as_str().or(input["commit"].as_str()).unwrap_or("nothing");
    if version != unit.source.hash {
        return Err(format!("the test measured another version than {}", unit.version));
    }
    let own = families(result);
    if !measured.families.is_empty() && own.iter().any(|f| !measured.families.contains(f)) {
        let about = own.iter().filter(|f| measured.families.contains(f)).count();
        return Err(format!(
            "no answer for this command alone: {about} of the {} independent examples in {} are about it, and {FEWEST_EXAMPLES} are needed",
            own.len(),
            measured.test
        ));
    }
    let empty = Vec::new();
    let arms = result["arms"].as_array().unwrap_or(&empty);
    let with_role =
        |role: &str| arms.iter().filter(|a| a["role"] == role).filter_map(|a| a["name"].as_str()).collect::<Vec<_>>();
    let baseline = *with_role("baseline").first().ok_or("the test has no side without a tool")?;
    let saving = saves(result, &measured.side, baseline)?;
    for control in with_role("control").into_iter().filter(|c| *c != measured.side) {
        if control != "does-nothing" && saves(result, control, baseline).is_err() {
            continue;
        }
        if saves(result, &measured.side, control).is_err() {
            return Err(format!(
                "the simpler way {control} saves too, and the test does not prove that this is better"
            ));
        }
    }
    Ok(saving)
}

fn saves(result: &Value, side: &str, against: &str) -> std::result::Result<String, String> {
    let empty = Vec::new();
    let all = result["comparisons"].as_array().unwrap_or(&empty);
    let one = all.iter().find(|c| c["arm"] == side && c["against"] == against);
    let one = one.ok_or(format!("the test does not compare {side} with {against}"))?;
    let checks = one["outcomes"].as_object().filter(|o| !o.is_empty()).ok_or("quality was not measured")?;
    for (name, check) in checks {
        if check["verdict"] != "held" {
            let (kept, of) = (&check["candidate"]["passed"], &check["candidate"]["total"]);
            return Err(format!("quality is not proven to hold: {name}, {kept} of {of}"));
        }
    }
    let metrics = one["metrics"].as_object().ok_or("the test has no measure")?;
    let (name, main) = metrics.iter().next().ok_or("the test has no measure")?;
    let examples = main["independent"].as_u64().unwrap_or(0);
    let change = main["geomean_change_pct"].as_f64().unwrap_or(0.0);
    if examples < FEWEST_EXAMPLES {
        return Err(format!("only {examples} independent examples, and {FEWEST_EXAMPLES} are needed"));
    }
    if one["state"] != "saves-quality-held" || main["verdict"] != "improves" {
        return Err(format!("no saving is proven: {name} {change:+.1}% against {against}"));
    }
    if main["stress"]["robust"] != true {
        return Err(format!("fragile: {name} {change:+.1}%, and one example more or less changes the answer"));
    }
    if let Some(slower) = metrics.iter().find(|(n, m)| n.contains("time") && m["verdict"] == "worsens") {
        return Err(format!("it costs time: {} is worse", slower.0));
    }
    Ok(format!("{name} {change:+.1}% against {against} with quality held, {examples} independent examples"))
}

fn asks_a_model(result: &Value) -> bool {
    let model = result["harness"]["model"].as_str().unwrap_or("none");
    result["harness"]["board"] == "Whole jobs" && !model.starts_with("none")
}

fn families(result: &Value) -> BTreeSet<String> {
    let empty = Vec::new();
    let items = result["items"].as_array().unwrap_or(&empty);
    items.iter().filter_map(|i| i["family"].as_str().or(i["id"].as_str())).map(str::to_string).collect()
}

fn examples(entry: &Entry, results: &Results) -> String {
    let Some(measured) = &entry.measured else { return "0".into() };
    let all = results.get(&measured.test).map(families).unwrap_or_default();
    all.iter().filter(|f| measured.families.is_empty() || measured.families.contains(f)).count().to_string()
}
