//! Text that a person hands over: what gets shorter, and that everything else comes back byte for byte.

mod common;

use common::{Home, NAME, PROGRAM, Tool, text};
use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const CUT: &str = "way = \"paste\"\noutput = { kind = \"json\", least = 20, most = 2000 }\ncall = [\"{unit}/tool\"]\n\
    measured = { test = \"work\", side = \"tool\" }";
const JSON: &str = "{ \"words\": [ \"one\", \"two\", \"three\" ],\n  \"more\": true }\n\n";

fn shorter() -> Tool<'static> {
    Tool { name: "alpha", script: "tr -d ' \\n'", entry: CUT }
}

fn hand_over(home: &Home, words: &[&str], given: &[u8]) -> Output {
    let mut command = home.start(PROGRAM);
    command.arg("paste").args(words).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(given);
    child.wait_with_output().unwrap()
}

/// The text and the line for the person. There is always exactly one line.
fn said(done: &Output) -> (String, String) {
    assert_eq!(done.status.code(), Some(0));
    let line = String::from_utf8(done.stderr.clone()).unwrap();
    assert!(line.starts_with(&format!("{NAME}: ")) && line.lines().count() == 1, "{line}");
    (String::from_utf8_lossy(&done.stdout).into_owned(), line)
}

fn unchanged(home: &Home, words: &[&str], given: &[u8], why: &str) {
    let done = hand_over(home, words, given);
    assert!(done.stdout == given, "{why}: the text has to come back byte for byte");
    let (_, line) = said(&done);
    assert!(line.contains("unchanged: ") && line.contains(why), "{line}");
}

fn row(state: &str, hash: &str) -> Value {
    let mut row = json!({"test": "work", "side": "tool", "function": "read JSON, pasted", "tool_hash": hash, "examples": 13,
        "state": state, "reason": if state == "on" { "proven" } else { "first-part" }, "why": format!("it is {state}")});
    if state == "named_loss" {
        row["reason"] = "named-loss".into();
        row["loss"] = json!({"words": "3 of 9 colours are missing"});
        row["saving"] = json!({"test": "work", "change_pct": -20.0, "total_change_pct": -30.0, "examples": 13, "title": "a recording", "jobs": "questions"});
    }
    row
}

fn results(home: &Home, list: &str, state: &str) {
    let (_, script) = home.manifest(&shorter(), "1.0");
    let hash = common::sum(&std::fs::read(script).unwrap());
    let mut file = json!({"schema": "ai-tool-bench-best/1", "version": format!("{list}-{state}"), "kind": "invented",
        "from": "a test", "choices": []});
    file[list] = json!([row(state, &hash)]);
    let place = home.write("best.json", file.to_string());
    home.say(&["update", text(&place), "--invented"]);
}

fn proven() -> Home {
    let home = Home::new();
    home.install(&shorter(), "1.0");
    results(&home, "pasted", "on");
    home
}

#[test]
fn a_proven_way_shortens_what_a_person_hands_over() {
    let home = proven();
    let short = JSON.replace([' ', '\n'], "");
    let place = home.write("work/data.json", JSON);
    for (words, given) in [(vec![], JSON), (vec!["-"], JSON), (vec!["--as", "json"], JSON), (vec![text(&place)], "")] {
        let (got, line) = said(&hand_over(&home, &words, given.as_bytes()));
        assert_eq!(got, short, "{words:?}");
        let sizes = format!("{} to {} bytes", JSON.len(), short.len());
        assert!(
            line.contains("JSON, by alpha.f: ")
                && line.contains(&sizes)
                && line.contains("nothing of the text is lost"),
            "{line}"
        );
    }
}

#[test]
fn a_text_stays_whole_unless_a_proof_is_there() {
    let home = Home::new();
    let bytes = JSON.as_bytes();
    unchanged(&home, &[], bytes, "no way for it is installed");
    home.install(&shorter(), "1.0");
    unchanged(&home, &[], bytes, "no way for it is on");
    results(&home, "pasted", "off");
    unchanged(&home, &[], bytes, "no way for it is on");
    home.say(&["policy", "commands"]);
    unchanged(&home, &[], bytes, "no way for it is on");
    results(&home, "pasted", "on");
    assert!(said(&hand_over(&home, &[], bytes)).0.len() < bytes.len());
    home.say(&["off"]);
    unchanged(&home, &[], bytes, "everything is off");
    std::fs::write(home.path("store/log"), "broken\tbroken\n").unwrap();
    home.say(&["on"]);
    unchanged(&home, &[], bytes, "is missing");
}

#[test]
fn a_test_of_a_command_proves_nothing_about_a_paste() {
    let home = Home::new();
    home.install(&shorter(), "1.0");
    results(&home, "choices", "on");
    unchanged(&home, &[], JSON.as_bytes(), "no way for it is on");
    assert!(home.say(&["list"]).contains("the test measured the text in another place"));
}

#[test]
fn a_named_loss_is_said_and_needs_the_yes() {
    let home = Home::new();
    home.install(&shorter(), "1.0");
    results(&home, "pasted", "named_loss");
    unchanged(&home, &[], JSON.as_bytes(), "alpha.f waits for your yes. Whole jobs cost");
    assert!(home.say(&["waiting"]).contains("3 of 9 colours"));
    home.say(&["accept", "alpha.f: 3 of 9 colours are missing"]);
    let (got, line) = said(&hand_over(&home, &[], JSON.as_bytes()));
    assert!(got.len() < JSON.len() && line.contains("In our tests of this way 3 of 9 colours are missing."), "{line}");
}

#[test]
fn a_tool_that_fails_gives_the_original_back() {
    for script in
        ["echo x; exit 3", "echo x; echo oops >&2", "cat; echo longer", "true", "kill -9 $$", "sleep 60", "echo; echo"]
    {
        let home = Home::new();
        let entry = format!("{CUT}\nwait_ms = 700");
        home.install(&Tool { name: "alpha", script, entry: &entry }, "1.0");
        home.say(&["switch", "alpha.f", "on"]);
        unchanged(&home, &[], JSON.as_bytes(), "alpha.f failed or gave nothing shorter");
    }
}

#[test]
fn nothing_is_guessed_about_a_text() {
    let home = proven();
    let script = home.write("work/part.js", "let one = 1;\n");
    unchanged(&home, &[], b"let one = 1;\n", "add --as js");
    unchanged(&home, &[], b"", "not plainly HTML, JSON or a log");
    unchanged(&home, &[], b"\xff\xfe\0broken\r\n", "not plainly HTML, JSON or a log");
    unchanged(&home, &[], b"{ \"half\": [ 1, 2, 3 ", "not plainly HTML, JSON or a log");
    unchanged(&home, &["--as", "json"], b"{ \"half\": [ 1, 2, 3 ", "no whole and valid JSON");
    unchanged(&home, &["--as", "text"], b"one\ntwo\n", "this is text, and no way for it is installed");
    unchanged(&home, &["--as", "ts"], b"let one: number = 1;", "no test measured TypeScript");
    unchanged(&home, &["--as", "js"], b"let one = 1;", "this is JavaScript, and no way for it is installed");
    unchanged(&home, &[], b"<!DOCTYPE html><p>x", "this is HTML, and no way for it is installed");
    unchanged(&home, &[], b"{ \"a\" : 1 }", "has 11 bytes, and alpha.f was measured with 20 to 2000");
    unchanged(&home, &[], format!("[ {} ]", vec!["1"; 2000].join(", ")).as_bytes(), "was measured with 20 to 2000");
    let done = home.ask(&["paste", text(&script)]);
    assert_eq!(done.stdout, b"let one = 1;\n");
    assert!(said(&done).1.contains("this is JavaScript"));
    for words in [
        &["paste", "missing.json"][..],
        &["paste", "--as"],
        &["paste", "--as", "cobol"],
        &["paste", "a", "b"],
        &["paste", "--clipboard", "a"],
        &["paste", "--other"],
    ] {
        home.refused(words);
    }
}

/// Two small programs that keep the clipboard in a file. `damage` is what the writer does to a shorter text.
fn board(home: &Home, reads: &str, writes: &str, damage: &str) {
    let place = home.path("board");
    home.command(
        reads,
        &format!("[ \"$1$2$3\" = \"${{1#-i}}$2${{3%-i}}\" ] || exec {} \"$@\"\ncat {}", "false", place.display()),
    );
    home.command(writes, &format!("cat > {0}.new; {damage}; mv {0}.new {0}", place.display()));
}

fn clipboard(home: &Home, variable: &str) -> Output {
    home.start(PROGRAM).args(["paste", "--clipboard"]).env(variable, "x").output().unwrap()
}

#[test]
fn the_clipboard_gets_the_shorter_text() {
    let short = JSON.replace([' ', '\n'], "");
    for (reads, writes, variable) in [
        ("wl-paste", "wl-copy", "WAYLAND_DISPLAY"),
        ("pbpaste", "pbcopy", "NOTHING"),
        ("powershell.exe", "", "NOTHING"),
    ] {
        let home = proven();
        home.write("board", JSON);
        if writes.is_empty() {
            let place = home.path("board");
            let script = format!("case \"$3\" in *Set-Clipboard*) cat > {0};; *) cat {0};; esac", place.display());
            home.command(reads, &script);
        } else {
            board(&home, reads, writes, "true");
        }
        let done = clipboard(&home, variable);
        assert!(done.stdout.is_empty() && said(&done).1.contains("JSON, by alpha.f"), "{reads}");
        assert_eq!(std::fs::read_to_string(home.path("board")).unwrap(), short, "{reads}");
        home.write("board", "words of a person");
        assert!(said(&clipboard(&home, variable)).1.contains("unchanged: "));
        assert_eq!(std::fs::read_to_string(home.path("board")).unwrap(), "words of a person");
    }
}

#[test]
fn a_clipboard_that_damages_the_text_gets_the_first_one_back() {
    let home = proven();
    home.write("board", JSON);
    let new = home.path("board.new");
    let damage = format!("[ $(wc -c < {0}) -gt 45 ] || echo damage >> {0}", new.display());
    board(&home, "pbpaste", "pbcopy", &damage);
    let done = clipboard(&home, "NOTHING");
    assert_eq!(done.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&done.stderr).contains("the clipboard is as it was"));
    assert_eq!(std::fs::read_to_string(home.path("board")).unwrap(), JSON);
}

#[test]
fn a_computer_without_a_clipboard_says_so() {
    let home = proven();
    let refused = home.start(PROGRAM).args(["paste", "--clipboard"]).env("PATH", home.path("bin")).output().unwrap();
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("no program for the clipboard is here"));
    home.command("pbpaste", "exit 1");
    home.command("pbcopy", "cat");
    let empty = clipboard(&home, "NOTHING");
    assert_eq!(empty.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&empty.stderr).contains("found no text in the clipboard"));
}

#[test]
fn a_way_for_pasted_text_never_touches_a_command() {
    let home = proven();
    home.command("cat-it", "echo original");
    assert_eq!(home.run(&["cat-it"]).stdout, b"original\n");
    let plan = std::fs::read_to_string(home.path("store/plan")).unwrap();
    let plan = std::fs::read_to_string(home.path("store/plans").join(plan)).unwrap();
    assert!(plan.ends_with("end\t0\n"), "{plan}");
    let second = Tool { name: "beta", ..shorter() };
    home.install(&second, "1.0");
    home.say(&["switch", "beta.f", "on"]);
    unchanged(&home, &[], JSON.as_bytes(), "no way for it is on");
}

#[test]
fn a_description_for_pasted_text_has_to_fit() {
    let home = Home::new();
    for (entry, why) in [
        ("way = \"paste\"\ncall = [\"{unit}/tool\"]", "needs the kind and the size"),
        (
            "way = \"paste\"\noutput = { kind = \"text\", least = 1, most = 9 }\ncall = [\"{unit}/tool\"]",
            "needs a way back",
        ),
        (
            "way = \"paste\"\ncommand = [\"cat\"]\noutput = { kind = \"json\", least = 1, most = 9 }\ncall = [\"{unit}/tool\"]",
            "has no command",
        ),
        (
            "way = \"paste\"\noutput = { kind = \"json\", least = 1, most = 9 }\ncall = [\"{unit}/tool\", \"{file}\"]",
            "standard input",
        ),
        (
            "way = \"filter\"\ncommand = [\"cat\"]\noutput = { kind = \"javascript\", least = 1, most = 9 }\ncall = [\"{unit}/tool\"]",
            "nobody can see",
        ),
        (
            "way = \"paste\"\noutput = { kind = \"html\", least = 1, most = 9 }\ncall = [\"{unit}/tool\"]\nwide_tables = { most_columns = 9, by = \"b.f\" }",
            "only a function for pasted JSON",
        ),
    ] {
        let (manifest, script) = home.manifest(&Tool { name: "alpha", script: "cat", entry }, "1.0");
        let said = home.refused(&["unit", "add", text(&manifest), "--from", text(&script)]);
        assert!(said.contains(why), "{said}");
    }
}

#[test]
fn the_line_about_a_pasted_text_stays_short() {
    let home = proven();
    let done = said(&hand_over(&home, &[], JSON.as_bytes())).1;
    assert!(done.len() <= 100, "{} letters: {done}", done.len());
    let not_plain = said(&hand_over(&home, &[], b"hello")).1;
    assert!(not_plain.len() <= 119, "{} letters: {not_plain}", not_plain.len());
}

const WIDE: &str = "way = \"paste\"\noutput = { kind = \"json\", least = 20, most = 40 }\ncall = [\"{unit}/tool\"]\n\
    measured = { test = \"both\", side = \"narrow\" }";

/// Two ways for pasted JSON that one test compared: `zeta` won it and reads less far than `alpha`.
fn compared() -> Home {
    let home = Home::new();
    let alpha = Tool { name: "alpha", script: "tr -d ' \\n'", entry: CUT };
    let zeta = Tool { name: "zeta", script: "printf '{}'", entry: WIDE };
    let mut rows = Vec::new();
    for (tool, test, side, state) in
        [(&alpha, "work", "tool", "on"), (&alpha, "both", "tool", "off"), (&zeta, "both", "narrow", "on")]
    {
        home.install(tool, "1.0");
        let (_, script) = home.manifest(tool, "1.0");
        let mut row = row(state, &common::sum(&std::fs::read(script).unwrap()));
        (row["test"], row["side"]) = (test.into(), side.into());
        rows.push(row);
    }
    let file = json!({"schema": "ai-tool-bench-best/1", "version": "v", "kind": "invented", "from": "a test",
        "choices": [], "pasted": rows});
    let place = home.write("best.json", file.to_string());
    home.say(&["update", text(&place), "--invented"]);
    home
}

#[test]
fn of_two_ways_that_one_test_compared_the_winner_goes_first_and_neither_is_lost() {
    let home = compared();
    let small = "{ \"one\": [1, 2, 3] }\n";
    let (got, line) = said(&hand_over(&home, &[], small.as_bytes()));
    assert!(got == "{}" && line.contains("JSON, by zeta.f: "), "{got} {line}");
    let (got, line) = said(&hand_over(&home, &[], JSON.as_bytes()));
    assert!(got == JSON.replace([' ', '\n'], "") && line.contains("JSON, by alpha.f: "), "{got} {line}");
    let list = home.say(&["list"]);
    assert!(list.contains("zeta.f goes first where both fit") && !list.contains("never share one"), "{list}");

    home.say(&["switch", "zeta.f", "off"]);
    let (_, line) = said(&hand_over(&home, &[], small.as_bytes()));
    assert!(line.contains("JSON, by alpha.f: "), "{line}");
}

/// A way that writes tables and hands wide ones on, a way that only takes the spaces out, and a third one for JSON.
/// Each won a test of its own and beat those after it, so all are on at the same time.
fn tables_and_spaces(installed: &[&str], most: usize) -> Home {
    let home = Home::new();
    let entry = |side: &str, most: usize| {
        format!(
            "way = \"paste\"\noutput = {{ kind = \"json\", least = 1, most = {most} }}\ncall = [\"{{unit}}/tool\"]\n\
             measured = {{ test = \"{side}\", side = \"{side}\" }}"
        )
    };
    let tables = format!("{}\nwide_tables = {{ most_columns = 9, by = \"spaces.f\" }}", entry("tables", 9000));
    let (spaces, other) = (entry("spaces", most), entry("other", 9000));
    let tools = [
        Tool { name: "tables", script: "cat >/dev/null; echo '[1]'", entry: &tables },
        Tool { name: "other", script: "cat >/dev/null; echo '[3]'", entry: &other },
        Tool { name: "spaces", script: "tr -d ' '", entry: &spaces },
    ];
    let mut rows = Vec::new();
    for (place, tool) in tools.iter().enumerate() {
        let (_, script) = home.manifest(tool, "1.0");
        let hash = common::sum(&std::fs::read(script).unwrap());
        for test in &tools[..=place] {
            let mut row = row(if test.name == tool.name { "on" } else { "off" }, &hash);
            (row["test"], row["side"]) = (test.name.into(), tool.name.into());
            rows.push(row);
        }
        if installed.contains(&tool.name) {
            home.install(tool, "1.0");
        }
    }
    let file = json!({"schema": "ai-tool-bench-best/1", "version": "v", "kind": "invented", "from": "a test",
        "choices": [], "pasted": rows});
    home.say(&["update", text(&home.write("best.json", file.to_string())), "--invented"]);
    home
}

/// Three rows, each with so many values that have a name.
fn rows_of(columns: usize) -> String {
    let row = (0..columns).map(|c| format!("\"key{c}\": {c}")).collect::<Vec<_>>().join(", ");
    format!("[ {{ {row} }}, {{ {row} }}, {{ {row} }} ]\n")
}

fn by(home: &Home, words: &[&str], given: &str) -> String {
    let line = said(&hand_over(home, words, given.as_bytes())).1;
    line.split_once("JSON, by ").and_then(|(_, rest)| rest.split_once(": ")).map_or(line.clone(), |(way, _)| way.into())
}

#[test]
fn json_with_a_wide_table_goes_to_the_way_that_only_takes_the_spaces_out() {
    let home = tables_and_spaces(&["tables", "other", "spaces"], 9000);
    for (columns, way) in [(2, "tables.f"), (9, "tables.f"), (10, "spaces.f"), (40, "spaces.f")] {
        assert_eq!(by(&home, &[], &rows_of(columns)), way, "{columns} columns");
    }
    assert_eq!(by(&home, &[], "{ \"no\": [ 1, 2, 3 ],  \"table\": true }"), "tables.f");
    let (wide, _) = said(&hand_over(&home, &[], rows_of(10).as_bytes()));
    assert_eq!(wide, rows_of(10).replace(' ', ""));
    let list = home.say(&["list"]);
    assert!(list.contains("tables.f goes first where both fit and no table gets more than 9 columns"), "{list}");
    assert!(list.contains("tables.f goes first where both fit, as"), "{list}");
}

#[test]
fn a_unit_file_names_a_way_for_pasted_json_that_exists() {
    let units: Vec<toml::Table> = std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("units"))
        .unwrap()
        .map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap().parse().unwrap())
        .collect();
    let ways: Vec<(String, &toml::Value)> = units
        .iter()
        .flat_map(|unit| unit["function"].as_array().unwrap().iter().map(move |way| (unit, way)))
        .map(|(unit, way)| (format!("{}.{}", unit["unit"].as_str().unwrap(), way["name"].as_str().unwrap()), way))
        .collect();
    let named: Vec<&str> =
        ways.iter().filter_map(|(_, way)| way.get("wide_tables")).map(|wide| wide["by"].as_str().unwrap()).collect();
    assert_eq!(named, ["jq.pasted-json"]);
    let (_, other) = ways.iter().find(|(id, _)| id == named[0]).unwrap();
    assert!(other["way"].as_str() == Some("paste") && other["output"]["kind"].as_str() == Some("json"));
}

#[test]
fn a_wide_table_stays_with_the_first_way_when_the_other_one_cannot_take_it() {
    let missing = tables_and_spaces(&["tables", "other"], 9000);
    assert_eq!(by(&missing, &[], &rows_of(12)), "tables.f", "not installed");

    let off = tables_and_spaces(&["tables", "other", "spaces"], 9000);
    off.say(&["switch", "spaces.f", "off"]);
    assert_eq!(by(&off, &[], &rows_of(12)), "tables.f", "switched off");
    off.say(&["switch", "spaces.f", "on"]);
    assert_eq!(by(&off, &[], &rows_of(12)), "spaces.f", "on again");

    let small = tables_and_spaces(&["tables", "other", "spaces"], 100);
    assert_eq!(by(&small, &[], &rows_of(12)), "tables.f", "too long for the other one");
}

#[test]
fn json_without_spaces_and_with_a_wide_table_stays_as_it_is() {
    let home = tables_and_spaces(&["tables", "other", "spaces"], 9000);
    unchanged(&home, &[], rows_of(12).replace([' ', '\n'], "").as_bytes(), "spaces.f failed or gave nothing shorter");
}

#[test]
fn a_person_can_force_either_way_for_json() {
    let home = tables_and_spaces(&["tables", "other", "spaces"], 9000);
    for (name, columns) in [("tables", 12), ("spaces", 2), ("tables.f", 12), ("spaces.f", 2)] {
        let way = format!("{}.f", name.trim_end_matches(".f"));
        assert_eq!(by(&home, &["--by", name], &rows_of(columns)), way);
    }
}

#[test]
fn without_the_way_for_tables_all_json_goes_to_the_other_one() {
    let home = tables_and_spaces(&["tables", "spaces"], 9000);
    home.say(&["switch", "tables.f", "off"]);
    for columns in [2, 12] {
        assert_eq!(by(&home, &[], &rows_of(columns)), "spaces.f");
    }
}

/// JSON with a list or an object of similar rows, drawn by a simple rule so that every run asks the same. In every
/// second one the rows share few of their short keys, so a table is hardly shorter than plain JSON.
fn drawn(seed: usize) -> String {
    let mut state = seed as u64 + 1;
    let mut draw = |most: u64| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) % most
    };
    let words = ["plain", "two words", "a, b", "", " x", "7", "true", "-1.50e3", "\\u00e9\\\"", "[2]{a,b}:", "é", "{"];
    let (rows, columns, inside) = (2 + draw(5), 5 + draw(9), draw(4));
    let (missing, keyed) = (draw(3) == 0, draw(2) == 0);
    let sparse = seed % 2 == 1;
    let (rows, columns) = if sparse { (2 + rows % 2, columns + 3) } else { (rows, columns) };
    let mut text = String::new();
    for row in 0..rows {
        let mut members = Vec::new();
        for column in 0..columns {
            let absent = if sparse { draw(5) < 3 } else { missing && draw(6) == 0 };
            if absent {
                continue;
            }
            let value = match draw(4) {
                0 => draw(100_000).to_string(),
                1 => "null".into(),
                2 => format!("[ {}, {{ \"n\": {} }} ]", draw(9), draw(9)),
                _ => format!("\"{}\"", words[draw(words.len() as u64) as usize]),
            };
            let value = match column < inside {
                true => format!("{{ \"from\": {value}, \"to\": {} }}", draw(99)),
                false => value,
            };
            let key = if sparse { "" } else { ["key", "a key, ", "k"][column as usize % 3] };
            members.push(format!("\"{key}{column}\": {value}"));
        }
        let name = if keyed { format!("\"row {row}\": ") } else { String::new() };
        text += &format!("{}{name}{{ {} }}", if row == 0 { "" } else { ",\n" }, members.join(", "));
    }
    let list = if keyed { format!("{{ {text} }}") } else { format!("[ {text} ]") };
    if draw(2) == 0 { list } else { format!("{{ \"about\": \"x\", \"all\": {list} }}") }
}

/// The most columns over the rows of any table in the short form, read from the lines over the rows.
fn widest_header(form: &str) -> usize {
    let columns = |line: &str| {
        let head = &line[line.rfind("]{")? + 2..line.strip_suffix("}:")?.len()];
        let (mut quoted, mut count) = (false, 1);
        for c in head.chars() {
            quoted ^= c == '"';
            count += usize::from(c == ',' && !quoted);
        }
        Some(count)
    };
    form.lines().filter_map(columns).max().unwrap_or(0)
}

/// `flavors json` and the choice before it count the same columns, so wide tables never come from the one and miss the other.
#[test]
fn the_choice_for_wide_tables_agrees_with_what_the_program_writes() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("flavors/Cargo.toml");
    if !package.exists() {
        return;
    }
    let made = Path::new(env!("CARGO_TARGET_TMPDIR")).join("flavors");
    let cargo = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--locked", "--offline", "--bin", "flavors", "--manifest-path", text(&package)])
        .args(["--target-dir", text(&made)])
        .status();
    assert!(cargo.unwrap().success());
    let home = tables_and_spaces(&["tables", "other", "spaces"], 9000);
    let mut seen = std::collections::BTreeMap::new();
    for seed in 0..400 {
        let json = drawn(seed);
        let file = home.write(&format!("work/{seed}.json"), &json);
        let done = Command::new(made.join("debug/flavors"))
            .arg("json")
            .stdin(std::fs::File::open(&file).unwrap())
            .output()
            .unwrap();
        assert!(done.stderr.is_empty(), "{json}");
        let form = String::from_utf8(done.stdout).unwrap();
        let columns = widest_header(&form);
        *seen.entry(columns).or_insert(0) += 1;
        assert_eq!(
            by(&home, &[], &json),
            if columns > 9 { "spaces.f" } else { "tables.f" },
            "{json}
{form}"
        );
    }
    assert!((8..=12).all(|columns| seen.contains_key(&columns)), "{seen:?}");
}

const PAGE: &str = "way = \"paste\"\noutput = { kind = \"html\", least = 1, most = 100000 }\ncall = [\"{unit}/tool\"]";

fn page(body: &str) -> String {
    format!("<!doctype html><html><head><title>A page of an invented shop</title></head><body>{body}</body></html>")
}

fn two_ways_for_pages() -> Home {
    let home = Home::new();
    let keeper = format!("{PAGE}\nform_fields = true");
    home.install(&Tool { name: "keeper", script: "cat >/dev/null; echo kept", entry: &keeper }, "1.0");
    home.install(&Tool { name: "plainer", script: "cat >/dev/null; echo plain", entry: PAGE }, "1.0");
    for way in ["keeper.f", "plainer.f"] {
        home.say(&["switch", way, "on"]);
    }
    home
}

#[test]
fn a_page_with_form_fields_goes_to_the_way_that_keeps_what_they_hold() {
    let home = two_ways_for_pages();
    for body in [
        "<input value='7'>",
        "<INPUT TYPE=\"checkbox\" checked>",
        "<input title='a > b' type=text>",
        "<select><option selected>2</option></select>",
        "<p>x</p><textarea\n>words</textarea>",
    ] {
        assert_eq!(said(&hand_over(&home, &[], page(body).as_bytes())).0, "kept\n", "{body}");
    }
}

#[test]
fn a_page_without_form_fields_goes_to_the_other_way() {
    let home = two_ways_for_pages();
    for body in [
        "<p>No field here, and an inputless word.</p>",
        "<input type=hidden value=1><input type=\"submit\"><input type='button'><button>Go</button>",
        "<input type=search placeholder=Find><input type=image><input type=reset>",
        "<!-- <select></select> --><script>w('<input>')</script><style>/* <textarea> */</style>",
        "<selection></selection>",
    ] {
        assert_eq!(said(&hand_over(&home, &[], page(body).as_bytes())).0, "plain\n", "{body}");
    }
}

#[test]
fn a_person_can_force_either_way() {
    let home = two_ways_for_pages();
    let (form, text) = (page("<input value=7>"), page("<p>words</p>"));
    for (words, given, got) in [
        (["--by", "plainer"], &form, "plain\n"),
        (["--by", "plainer.f"], &form, "plain\n"),
        (["--by", "keeper"], &text, "kept\n"),
    ] {
        assert_eq!(said(&hand_over(&home, &words, given.as_bytes())).0, got, "{words:?}");
    }
    unchanged(&home, &["--by", "keep"], form.as_bytes(), "no way named keep is on for HTML");
}

#[test]
fn a_log_and_both_page_ways_wait_for_a_yes_each_and_then_work_side_by_side() {
    const LOG: &str = "way = \"paste\"\noutput = { kind = \"log\", least = 1, most = 100000 }\n\
        call = [\"{unit}/tool\"]\nback = [\"{unit}/tool\", \"--back\"]\nsame = \"bytes\"";
    let folds = "if [ \"${1-}\" = --back ]; then sed 's/^~/2026-12-29 10:00:00 INFO /'; \
        else sed 's/^2026-12-29 10:00:00 INFO /~/'; fi";
    let measured = |entry: &str, side: &str| format!("{entry}\nmeasured = {{ test = \"work\", side = \"{side}\" }}");
    let entries = [
        measured(&format!("{PAGE}\nform_fields = true"), "keeper"),
        measured(PAGE, "plainer"),
        measured(&format!("{LOG}\nloss = \"times are written in a short form\""), "folds"),
    ];
    let tools = [
        Tool { name: "keeper", script: "cat >/dev/null; echo kept", entry: &entries[0] },
        Tool { name: "plainer", script: "cat >/dev/null; echo plain", entry: &entries[1] },
        Tool { name: "folds", script: folds, entry: &entries[2] },
    ];
    let home = Home::new();
    let rows: Vec<Value> = tools
        .iter()
        .map(|tool| {
            home.install(tool, "1.0");
            let (_, script) = home.manifest(tool, "1.0");
            let mut row = row("named_loss", &common::sum(&std::fs::read(script).unwrap()));
            row["side"] = tool.name.into();
            row["function"] =
                if tool.name == "folds" { "read a log, pasted" } else { "read a web page, pasted" }.into();
            row["change_pct"] = json!(-20.0);
            row["total_change_pct"] = json!(-30.0);
            row
        })
        .collect();
    let file = json!({"schema": "ai-tool-bench-best/1", "version": "three", "kind": "invented", "from": "a test",
        "choices": [], "pasted": rows});
    home.say(&["update", text(&home.write("best.json", file.to_string())), "--invented"]);

    let log: String = (0..9).map(|n| format!("2026-12-29 10:00:00 INFO request {n}\n")).collect();
    let (form, words) = (page("<input value=7>"), page("<p>words</p>"));
    let yes = "accept 'folds.f: times are written in a short form'";
    unchanged(&home, &[], log.as_bytes(), yes);
    unchanged(&home, &["--by", "folds"], log.as_bytes(), "no way named folds is on for a log");
    unchanged(&home, &[], form.as_bytes(), "waits for your yes");
    assert!(home.say(&["waiting"]).contains("    changes     times are written in a short form\n"));
    assert!(home.refused(&["accept", "folds.f: 3 of 9 colours are missing"]).contains(yes));

    home.say(&["accept", "folds.f: times are written in a short form"]);
    unchanged(&home, &[], words.as_bytes(), "waits for your yes");
    for way in ["keeper", "plainer"] {
        home.say(&["accept", &format!("{way}.f: 3 of 9 colours are missing")]);
    }
    let short = log.replace("2026-12-29 10:00:00 INFO ", "~");
    for (words, given, got) in [
        (&[] as &[&str], &log, short.as_str()),
        (&["--by", "folds.f"], &log, &short),
        (&[], &form, "kept\n"),
        (&[], &words, "plain\n"),
        (&["--by", "keeper"], &words, "kept\n"),
        (&["--by", "plainer.f"], &form, "plain\n"),
    ] {
        assert_eq!(said(&hand_over(&home, words, given.as_bytes())).0, got, "{words:?}");
    }
    unchanged(&home, &["--by", "keeper"], log.as_bytes(), "no way named keeper is on for a log");
    unchanged(&home, &["--by", "folds"], form.as_bytes(), "no way named folds is on for HTML");

    home.say(&["accept", "--not", "folds.f"]);
    unchanged(&home, &[], log.as_bytes(), yes);
    assert_eq!(said(&hand_over(&home, &[], words.as_bytes())).0, "plain\n", "the yes to a page stays");
}

#[test]
fn a_form_page_stays_whole_when_no_way_that_keeps_the_fields_is_on() {
    let home = two_ways_for_pages();
    home.say(&["switch", "keeper.f", "off"]);
    let form = page("<input value=7>");
    unchanged(&home, &[], form.as_bytes(), "switch keeper.f on");
    assert_eq!(said(&hand_over(&home, &[], page("<p>words</p>").as_bytes())).0, "plain\n");
}

fn rewriter(markdown: &str) -> Home {
    let home = Home::new();
    let entry = format!("{PAGE}\nrewrites_addresses = true");
    let script = format!("cat >/dev/null; printf '%s\\n' '{markdown}'");
    home.install(&Tool { name: "rewriter", script: &script, entry: &entry }, "1.0");
    home.say(&["switch", "rewriter.f", "on"]);
    home
}

#[test]
fn each_address_comes_back_as_the_page_wrote_it() {
    let home = rewriter(
        "[a](https://a.example/x?next=%2Fy%2Fz&q=a%27) ![i](/i.png?v=1%2F2 \"t\") [b](/p_%28q%29) [c](https://a.example/plain)",
    );
    let given = page(concat!(
        "<a href=\"https://a.example/x?next=/y/z&amp;q=a'\">a</a><img src='/i.png?v=1/2'>",
        "<!-- <a href=/p_%28q%29> --><a href=/p_(q)>b</a><a href=\"https://a.example/plain\">c</a>"
    ));
    assert_eq!(
        said(&hand_over(&home, &[], given.as_bytes())).0,
        "[a](https://a.example/x?next=/y/z&q=a') ![i](/i.png?v=1/2 \"t\") [b](/p_(q)) [c](https://a.example/plain)\n"
    );
}

#[test]
fn two_spellings_of_one_address_are_told_apart_by_their_order() {
    let home = rewriter("[a](/x%2Fy) [b](/x%2Fy)");
    let given = page("<a href=\"/x%2Fy\">a</a><a href=\"/x/y\">b</a>");
    assert_eq!(said(&hand_over(&home, &[], given.as_bytes())).0, "[a](/x%2Fy) [b](/x/y)\n");
    let other = rewriter("[a](/x%2Fz) [b](/x%2Fz)");
    let given = page("<a href=\"/x/z\">a</a><a href=\"/x%2fz\">b</a>");
    assert_eq!(said(&hand_over(&other, &[], given.as_bytes())).0, "[a](/x/z) [b](/x%2fz)\n");
}

#[test]
fn a_page_stays_whole_when_an_address_cannot_be_told_for_certain() {
    for (markdown, body) in
        [("[a](/x%2Fy)", "<a href=\"/x/y\">a</a><a href=\"/x%2fy\">b</a>"), ("[a](/x%2Fy)", "<p>no link here</p>")]
    {
        let home = rewriter(markdown);
        unchanged(&home, &[], page(body).as_bytes(), "address");
    }
}

#[test]
fn code_and_addresses_that_markdown_cannot_hold_stay_as_converted() {
    let markdown = "`[a](/x%2Fy)` [b](/a%20b)";
    let home = rewriter(markdown);
    let given = page("<code>[a](/x%2Fy)</code><a href=\"/x/y\">c</a><a href=\"/a b\">b</a>");
    assert_eq!(said(&hand_over(&home, &[], given.as_bytes())).0, format!("{markdown}\n"));
}
