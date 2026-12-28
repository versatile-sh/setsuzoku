mod common;

use common::{run, shortened, unchanged};

/// The text without the white space outside of strings.
fn dense(json: &str) -> String {
    let (mut inside, mut escaped) = (false, false);
    json.chars()
        .filter(|c| {
            let keep = inside || !c.is_ascii_whitespace();
            if *c == '"' && !escaped {
                inside = !inside;
            }
            escaped = inside && *c == '\\' && !escaped;
            keep
        })
        .collect()
}

fn there_and_back(json: &str) -> String {
    let short = shortened(&["json"], json);
    assert_eq!(shortened(&["json", "--back"], &short), dense(json), "{short}");
    short
}

#[test]
fn a_list_of_similar_objects_becomes_a_table() {
    let json = r#"{"total": 2, "users": [
        {"id": 1, "name": "Ada", "at": {"x": 1.0, "y": "1e5"}},
        {"id": 12345678901234567890, "name": "B, c", "at": {"x": 1e5, "y": "\u00e9"}}]}"#;
    let short = "{\"total\":2,\"users\":[2]{id,name,at{x,y}}:\n1,Ada,1.0,\"1e5\"\n\
                 12345678901234567890,\"B, c\",1e5,\"\\u00e9\"\n}";
    assert_eq!(there_and_back(json), short);
}

#[test]
fn objects_under_names_and_missing_keys_have_their_own_form() {
    let map = r#"{"first": {"size": 1, "kind": "a"}, "second": {"size": 2, "kind": "b"}}"#;
    assert_eq!(there_and_back(map), "[2:]{size,kind}:\nfirst,1,a\nsecond,2,b\n");
    let gaps = r#"[{"name": "a", "size": 1}, {"name": "b"}, {"name": "c", "size": null}]"#;
    assert_eq!(there_and_back(gaps), "(empty place = key absent)\n[3]{name,size}:\na,1\nb,\nc,null\n");
}

#[test]
fn every_value_keeps_its_exact_spelling() {
    let odd = r#"["", "true", "null", "-0", "01", " a", "a ", "{", "[1]:", "a\nb", "a\"b", "x,y", "é", "{}"]"#;
    let rows: Vec<String> = odd[1..odd.len() - 1]
        .split(", ")
        .map(|v| format!("{{\"a long key\": {v}, \"b\": [{{}}, []], \"c\": -1.50E+2}}"))
        .collect();
    there_and_back(&format!("[{}]", rows.join(",")));
    for json in
        [r#"[{"a":1},{"b":2}]"#, r#"[{"a":1,"b":2},{"b":2,"a":1}]"#, r#"[{},{}]"#, r#"{"a":{},"a":[]}"#, "[]", "0"]
    {
        there_and_back(json);
    }
}

#[test]
fn broken_json_stays_as_it_is() {
    for input in ["", "{", "[1,]", "{\"a\" 1}", "01", "1.", "\"a\nb\"", "[1] [2]", "NaN", "{'a':1}", "\"\\x\""] {
        unchanged(&["json"], input.as_bytes());
    }
    for input in ["[2]{a}:\n1", "[999999999999]{a}:\n1", "[1]{a}\n1", "[1:]{a}:\nx"] {
        unchanged(&["json", "--back"], input.as_bytes());
    }
    unchanged(&["json"], "[".repeat(100_000).as_bytes());
    assert_eq!(run(&["yaml"], b"x").status.code(), Some(2));
}

#[test]
fn the_note_for_empty_places_stays_short() {
    let short = there_and_back(r#"[{"name":"a","size":1},{"name":"b"},{"name":"c","size":null}]"#);
    let note = short.lines().next().unwrap();
    assert!(note.starts_with('(') && note.len() <= 26, "{note}");
}
