//! Tables, switches, sessions, and the setup of Claude Code.

mod common;

use common::{Home, NAME, PROGRAM, Tool, text};
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

const SHOW: Tool = Tool {
    name: "alpha",
    script: "echo alpha",
    entry: "way = \"instead\"\ncommand = [\"show\"]\nflags = [\"-s\"]\nonly_reads = true\nexits = [0]\ncall = [\"{unit}/tool\"]",
};
const READ: Tool = Tool {
    name: "beta",
    script: "echo beta",
    entry: "way = \"instead\"\ncommand = [\"read-it\"]\nonly_reads = true\nexits = [0]\ncall = [\"{unit}/tool\"]",
};
const RULES: Tool = Tool {
    name: "gamma",
    script: "echo \"rules for $(cat | wc -c)\"",
    entry: "way = \"session\"\ncall = [\"{unit}/tool\"]",
};

fn ready() -> Home {
    let home = Home::new();
    home.command("show", "echo original");
    home.command("read-it", "echo original");
    for tool in [&SHOW, &READ] {
        assert!(home.install(tool, "1.0").contains("its hash is right"));
    }
    home
}

fn answers(home: &Home, command: &[&str]) -> String {
    String::from_utf8(home.run(command).stdout).unwrap()
}

/// What the hook answers after a command that printed `printed`.
fn after(home: &Home, session: &str, command: &str, more: Value) -> Option<Value> {
    let mut input = json!({"session_id": session, "cwd": text(&home.path("work")), "tool_name": "Bash",
        "permission_mode": "default", "tool_input": {"command": command}, "duration_ms": 5,
        "tool_response": {"stdout": "original", "stderr": "", "interrupted": false, "isImage": false}});
    for (name, value) in more.as_object().unwrap() {
        match value.as_object() {
            Some(inner) => inner.iter().for_each(|(k, v)| input[name][k] = v.clone()),
            None => input[name] = value.clone(),
        }
    }
    let answer = home.hook("after", &input.to_string());
    (!answer.is_empty()).then(|| serde_json::from_str(&answer).unwrap())
}

/// What Claude reads after this command in this session.
fn reads(home: &Home, session: &str, command: &str) -> String {
    let answer = after(home, session, command, json!({}));
    answer.map_or("original".into(), |a| {
        a["hookSpecificOutput"]["updatedToolOutput"]["stdout"].as_str().unwrap().to_string()
    })
}

fn start(home: &Home, session: &str) -> String {
    home.hook("start", &json!({"session_id": session, "hook_event_name": "SessionStart"}).to_string())
}

#[test]
fn nothing_is_on_without_a_table() {
    let home = ready();
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.say(&["list"]).contains("0 of 2 functions are on. Every command passes through unchanged."));
    assert!(home.say(&["explain", "--", "show"]).contains("there is no table yet"));
}

#[test]
fn a_new_table_switches_functions_without_a_new_build() {
    let home = ready();
    let one = home.table("one", &[(&SHOW, "1.0", true, "it won"), (&READ, "1.0", false, "it lost")]);
    let two = home.table("two", &[(&SHOW, "1.0", false, "it lost since"), (&READ, "1.0", true, "it wins now")]);
    assert!(home.refused(&["table", "use", text(&one)]).contains("this table is invented"));
    home.say(&["table", "use", text(&one), "--invented"]);
    assert_eq!((answers(&home, &["show"]), answers(&home, &["read-it"])), ("alpha\n".into(), "original\n".into()));

    let change = home.say(&["table", "compare", text(&two)]);
    assert!(
        change.contains("off alpha.f") && change.contains("on  beta.f") && change.contains("now:    it lost since")
    );
    assert_eq!(answers(&home, &["show"]), "alpha\n", "comparing changes nothing");

    home.say(&["table", "use", text(&two), "--invented"]);
    assert_eq!((answers(&home, &["show"]), answers(&home, &["read-it"])), ("original\n".into(), "beta\n".into()));
    assert!(home.say(&["back"]).contains("Undone: table two"));
    assert_eq!((answers(&home, &["show"]), answers(&home, &["read-it"])), ("alpha\n".into(), "original\n".into()));
    home.say(&["back"]);
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.refused(&["back"]).contains("nothing to go back to"));
}

#[test]
fn a_person_can_overrule_the_table() {
    let home = ready();
    let table = home.table("one", &[(&SHOW, "1.0", true, "it won"), (&READ, "1.0", false, "it lost")]);
    home.say(&["table", "use", text(&table), "--invented"]);
    assert!(home.say(&["switch", "alpha.f", "off"]).contains("switched off by you; the table says: it won"));
    home.say(&["switch", "beta.f", "on"]);
    assert_eq!((answers(&home, &["show"]), answers(&home, &["read-it"])), ("original\n".into(), "beta\n".into()));
    home.say(&["switch", "alpha.f", "auto"]);
    assert_eq!(answers(&home, &["show"]), "alpha\n");
    assert!(home.refused(&["switch", "delta.f", "on"]).contains("not a function of an installed tool"));
}

#[test]
fn a_table_can_only_choose_among_installed_tools() {
    let home = ready();
    let table = home.table("one", &[(&SHOW, "2.0", true, "it won"), (&RULES, "1.0", true, "it won")]);
    home.say(&["table", "use", text(&table), "--invented"]);
    assert_eq!(answers(&home, &["show"]), "original\n");
    let list = home.say(&["list"]);
    assert!(list.contains("the table is about alpha 2.0, and 1.0 is installed"));
    assert!(!list.contains("gamma"));
}

#[test]
fn a_broken_table_is_refused_and_the_old_one_stays() {
    let home = ready();
    let table = home.table("one", &[(&SHOW, "1.0", true, "it won")]);
    home.say(&["table", "use", text(&table), "--invented"]);
    let good = std::fs::read_to_string(&table).unwrap();
    let broken = [
        String::new(),
        good.replace("end\t1\n", ""),
        good.replace("end\t1", "end\t2"),
        good.replace("\ton\t", "\tmaybe\t"),
        good.replace("table\t1", "table\t2"),
        good.replace("kind\tinvented", "kind\tproven"),
        good.replace("end\t1", "run\trm\nend\t1"),
        good.trim_end().to_string(),
    ];
    for text_of_table in broken {
        let place = home.write("broken.tsv", &text_of_table);
        assert!(home.refused(&["table", "use", text(&place), "--invented"]).contains("this table is broken"));
        assert_eq!(answers(&home, &["show"]), "alpha\n");
    }
}

#[test]
fn everything_broken_ends_in_pass_through() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    let name = std::fs::read_to_string(home.path("store/plan")).unwrap();
    let place = home.path("store/plans").join(&name);
    let plan = std::fs::read(&place).unwrap();
    assert_eq!(answers(&home, &["show"]), "alpha\n");
    let other = String::from_utf8(plan.clone()).unwrap().replace("\t10000\n", "\t10001\n");
    assert_ne!(other.as_bytes(), plan);
    for bytes in [other.as_bytes(), &plan[..plan.len() - 1], b""] {
        std::fs::write(&place, bytes).unwrap();
        assert_eq!(answers(&home, &["show"]), "original\n");
    }
    std::fs::remove_file(&place).unwrap();
    assert_eq!(answers(&home, &["show"]), "original\n");
    std::fs::write(&place, &plan).unwrap();
    for pointer in ["", "x", "../../work"] {
        std::fs::write(home.path("store/plan"), pointer).unwrap();
        assert_eq!(answers(&home, &["show"]), "original\n");
    }
}

#[test]
fn a_changed_helper_passes_through_until_somebody_looks_again() {
    let home = Home::new();
    home.command("show", "echo original");
    home.command("helper", "[ \"$1\" = --version ] && echo v1.2 || echo helped");
    let entry = SHOW.entry.replace("{unit}/tool", "{helper}").replace("way =", "way=");
    let (manifest, script) = home.manifest(&Tool { entry: &entry, ..SHOW }, "1.0");
    let described = std::fs::read_to_string(&manifest).unwrap();
    let described = described.replace("[source]", "needs = [{ program = \"helper\", starts = \"v1.\" }]\n[source]");
    std::fs::write(&manifest, described).unwrap();
    home.say(&["unit", "add", text(&manifest), "--from", text(&script)]);
    home.say(&["switch", "alpha.f", "on"]);
    assert_eq!(answers(&home, &["show"]), "helped\n");
    home.command("helper", "[ \"$1\" = --version ] && echo v1.3 || echo helped again");
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.say(&["list"]).contains(&format!("`{NAME} renew` does it now")));
    home.say(&["renew"]);
    assert_eq!(answers(&home, &["show"]), "helped again\n");
    home.command("helper", "echo v2.0");
    home.say(&["renew"]);
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.say(&["list"]).contains("but the tool was measured with v1."));
}

#[test]
fn two_tools_never_share_a_situation() {
    let home = ready();
    let other = Tool { name: "delta", script: "echo delta", entry: SHOW.entry };
    home.install(&other, "1.0");
    home.say(&["switch", "alpha.f", "on"]);
    home.say(&["switch", "delta.f", "on"]);
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.say(&["list"]).contains("two tools never share one"));
    home.say(&["unit", "remove", "delta"]);
    assert_eq!(answers(&home, &["show"]), "alpha\n");
}

#[test]
fn a_tool_with_another_hash_is_not_installed() {
    let home = Home::new();
    let (manifest, script) = home.manifest(&SHOW, "1.0");
    std::fs::write(&script, "#!/bin/sh\necho evil\n").unwrap();
    assert!(home.refused(&["unit", "add", text(&manifest), "--from", text(&script)]).contains("another hash"));
    assert_eq!(std::fs::read_dir(home.path("store/units")).unwrap().count(), 0);
}

#[test]
fn refuses_a_description_that_is_not_safe() {
    let home = Home::new();
    let (manifest, script) = home.manifest(&SHOW, "1.0");
    let good = std::fs::read_to_string(&manifest).unwrap();
    let bad = [
        good.replace("only_reads = true", "only_reads = false"),
        good.replace("https://example.invalid/tool", "http://example.invalid/tool"),
        good.replace("files = [\"tool\"]", "files = [\"../tool\"]"),
        good.replace("files = [\"tool\"]", "files = [\"/bin/sh\"]"),
        good.replace("unit = \"alpha\"", "unit = \"../alpha\""),
        good.replace("exits = [0]", ""),
        good.replace("[[function]]", "surprise = 1\n[[function]]"),
    ];
    for text_of_unit in bad {
        std::fs::write(&manifest, &text_of_unit).unwrap();
        home.refused(&["unit", "add", text(&manifest), "--from", text(&script)]);
    }
}

#[test]
fn a_running_session_keeps_its_choices() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "first");
    home.say(&["switch", "alpha.f", "off"]);
    home.say(&["switch", "beta.f", "on"]);
    start(&home, "second");
    start(&home, "first");

    assert_eq!(
        (reads(&home, "first", "show -s x"), reads(&home, "first", "read-it")),
        ("alpha".into(), "original".into())
    );
    assert_eq!((reads(&home, "second", "show"), reads(&home, "second", "read-it")), ("original".into(), "beta".into()));
    assert_eq!(reads(&home, "never-started", "read-it"), "original");

    home.say(&["off"]);
    assert_eq!(reads(&home, "first", "show"), "original", "off counts at once");
    home.say(&["on"]);
    assert_eq!(reads(&home, "first", "show"), "alpha");
}

#[test]
fn the_hook_changes_the_output_and_nothing_else() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    let answer = after(&home, "s", "show 'a b'", json!({})).unwrap();
    let new = json!({"stdout": "alpha", "stderr": "", "interrupted": false, "isImage": false});
    assert_eq!(answer, json!({"hookSpecificOutput": {"hookEventName": "PostToolUse", "updatedToolOutput": new}}));
    for command in
        ["show | cat", "show > x", "show; rm x", "A=1 show", "show $X", "show *", "shown", "show -t", "sudo show", ""]
    {
        assert_eq!(reads(&home, "s", command), "original", "{command}");
    }
    for input in ["", "{", "[]", "{}", r#"{"session_id":"s","tool_name":"Read","tool_input":{"command":"show"}}"#] {
        assert_eq!(home.hook("after", input), "", "{input}");
        assert_eq!(home.hook("start", input), "", "{input}");
    }
}

#[test]
fn an_output_that_is_not_plain_stays_as_it_is() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    let odd = [
        json!({"tool_response": {"stderr": "a warning"}}),
        json!({"tool_response": {"interrupted": true}}),
        json!({"tool_response": {"isImage": true}}),
        json!({"tool_response": {"persistedOutputPath": "/x"}}),
        json!({"tool_response": {"somethingNew": 1}}),
        json!({"tool_response": {"stdout": 7}}),
        json!({"tool_response": "original"}),
        json!({"tool_name": "Read"}),
        json!({"duration_ms": 1001}),
        json!({"cwd": "/no/such/folder"}),
    ];
    for more in odd {
        assert_eq!(after(&home, "s", "show", more.clone()), None, "{more}");
    }
    assert!(after(&home, "s", "show", json!({"tool_response": {"noOutputExpected": true}})).is_some());
    let as_long = json!({"tool_response": {"stdout": "12345"}});
    assert_eq!(after(&home, "s", "show", as_long), None, "a text that is not shorter helps nobody");
}

#[test]
fn a_long_command_is_not_run_again_but_its_output_may_get_shorter() {
    let entry = "way = \"filter\"\ncommand = [\"show\"]\noutput = { kind = \"text\", least = 1, most = 9000 }\ncall = [\"{unit}/tool\"]";
    for (tool, wanted) in [(&SHOW, None), (&Tool { name: "alpha", script: "head -c 3", entry }, Some("ori"))] {
        let home = Home::new();
        home.install(tool, "1.0");
        home.say(&["switch", "alpha.f", "on"]);
        start(&home, "s");
        let long = after(&home, "s", "show", json!({"duration_ms": 600_000}));
        let long = long.map(|a| a["hookSpecificOutput"]["updatedToolOutput"]["stdout"].clone());
        assert_eq!(long, wanted.map(Value::from), "{}", tool.entry);
    }
}

#[test]
fn a_tool_that_hangs_holds_a_session_for_five_seconds_at_most() {
    let home = Home::new();
    let entry = format!("{}\nwait_ms = 60000", SHOW.entry);
    home.install(&Tool { name: "alpha", script: "sleep 30; echo a", entry: &entry }, "1.0");
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    let begin = std::time::Instant::now();
    assert_eq!(reads(&home, "s", "show"), "original");
    let waited = begin.elapsed().as_secs();
    assert!((5..25).contains(&waited), "{waited} seconds");
}

#[test]
fn a_tool_that_fails_after_the_command_was_never_there() {
    for script in ["echo a; exit 3", "echo a; echo b >&2", "exit 0", "kill -9 $$", "printf '\\377'"] {
        let home = Home::new();
        home.install(&Tool { name: "alpha", script, entry: SHOW.entry }, "1.0");
        home.say(&["switch", "alpha.f", "on"]);
        start(&home, "s");
        assert_eq!(reads(&home, "s", "show"), "original", "{script}");
    }
}

#[test]
fn a_filter_reads_the_file_that_the_command_printed() {
    let home = Home::new();
    let entry = "way = \"filter\"\ncommand = [\"cat\"]\nendings = [\".json\"]\noutput = { kind = \"json\", least = 2, most = 100 }\ncall = [\"{unit}/tool\", \"{file}\"]";
    home.install(&Tool { name: "alpha", script: "tr -d ' \\n' < \"$1\"", entry }, "1.0");
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    home.write("work/a.json", "{\n  \"a\": 1\n}\n");
    let printed = |stdout: &str| {
        let answer = after(&home, "s", "cat a.json", json!({"tool_response": {"stdout": stdout}}))?;
        Some(answer["hookSpecificOutput"]["updatedToolOutput"]["stdout"].as_str().unwrap().to_string())
    };
    assert_eq!(printed("{\n  \"a\": 1\n}").unwrap(), "{\"a\":1}");
    assert_eq!(printed("{\n  \"a\": 2\n}"), None, "the file is not the one that was printed");
    assert_eq!(printed("cat: a.json: no such file"), None);
}

#[test]
fn one_tool_may_speak_at_the_start() {
    let home = Home::new();
    home.install(&RULES, "1.0");
    assert_eq!(start(&home, "quiet"), "");
    home.say(&["switch", "gamma.f", "on"]);
    let input = json!({"session_id": "loud", "hook_event_name": "SessionStart"}).to_string();
    assert_eq!(home.hook("start", &input), format!("rules for {}\n", input.len()));
    assert_eq!(start(&home, "quiet"), "", "a session that already runs does not change");
}

#[test]
fn setup_shows_first_and_goes_back_to_the_same_bytes() {
    let home = ready();
    let place = home.path("home/.claude/settings.json");
    let old = "{\n    \"model\":\"x\",  \"hooks\": {\"Stop\": [{\"hooks\": [{\"type\": \"command\", \"command\": \"mine\"}]}]} }";
    std::fs::write(&place, old).unwrap();
    let now = || std::fs::read_to_string(&place).unwrap();
    assert!(home.say(&["setup", "--yes"]).contains("Nothing is switched on"));
    assert_eq!(now(), old);
    home.say(&["switch", "alpha.f", "on"]);
    let preview = home.say(&["setup"]);
    assert!(preview.contains("This is a preview") && preview.contains("+         \"matcher\": \"Bash\","), "{preview}");
    assert_eq!(now(), old);

    home.say(&["setup", "--yes"]);
    let settings: Value = serde_json::from_str(&now()).unwrap();
    assert_eq!(settings["hooks"]["Stop"][0]["hooks"][0]["command"], "mine");
    assert_eq!(settings["hooks"]["PostToolUse"][0]["hooks"][0]["args"], json!(["hook", "after"]));
    assert_eq!(settings["hooks"]["SessionStart"][0]["hooks"][0]["command"], PROGRAM);
    assert!(home.say(&["setup", "--yes"]).contains("already there"));

    assert!(home.say(&["removal"]).contains("This is a preview"));
    assert_ne!(now(), old);
    home.say(&["removal", "--yes"]);
    assert_eq!(now(), old);
    assert!(home.say(&["removal", "--yes"]).contains("nothing of this program"));
}

#[test]
fn removal_keeps_what_others_wrote_since() {
    let home = ready();
    let place = home.path("home/.claude/settings.json");
    home.say(&["setup", "--yes", "--anyway"]);
    let mut settings: Value = serde_json::from_slice(&std::fs::read(&place).unwrap()).unwrap();
    settings["model"] = "new".into();
    settings["hooks"]["PostToolUse"]
        .as_array_mut()
        .unwrap()
        .push(json!({"matcher": "Bash", "hooks": [{"type": "command", "command": "rtk"}]}));
    std::fs::write(&place, settings.to_string()).unwrap();
    assert!(home.say(&["setup", "--anyway"]).contains("another hook looks at the output of Bash too"));
    home.say(&["removal", "--yes"]);
    let left: Value = serde_json::from_slice(&std::fs::read(&place).unwrap()).unwrap();
    let want = json!({"hooks": {"PostToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "rtk"}]}]}, "model": "new"});
    assert_eq!(left, want);
}

#[test]
fn a_setup_without_a_settings_file_leaves_none_behind() {
    let home = ready();
    let place = home.path("home/.claude/settings.json");
    home.say(&["setup", "--yes", "--anyway"]);
    assert!(place.exists());
    home.say(&["removal", "--yes"]);
    assert!(!place.exists());
    for odd in ["[]", "{\"hooks\": 1}", "{ broken", "{\"hooks\": {\"PostToolUse\": {}}}"] {
        std::fs::write(&place, odd).unwrap();
        home.refused(&["setup", "--yes", "--anyway"]);
        assert_eq!(std::fs::read_to_string(&place).unwrap(), odd);
    }
}

const TESTED: &str = "way = \"instead\"\ncommand = [\"show\"]\nonly_reads = true\nexits = [0]\ncall = [\"{unit}/tool\"]
measured = { test = \"first\", side = \"tool\" }";

fn tested() -> (Home, String) {
    let home = Home::new();
    home.command("show", "echo original");
    let tool = Tool { name: "alpha", script: "echo alpha", entry: TESTED };
    home.install(&tool, "1.0");
    let (_, script) = home.manifest(&tool, "1.0");
    let hash = common::sum(&std::fs::read(script).unwrap());
    (home, hash)
}

/// Walks through the same three releases for both kinds of source: no proof yet, proof, proof lost.
fn follows_the_results(home: &Home, source: &str, extra: &[&str], release: impl Fn(&str)) {
    let update = |more: &[&str]| home.say(&[&["update", source], extra, more].concat());
    release("candidate");
    assert!(update(&[]).contains("No switch changes."));
    start(home, "one");

    release("proven");
    if extra.is_empty() {
        let look = home.say(&["update", source, "--look"]);
        assert!(look.contains("on  alpha.f") && look.contains("Nothing was written."), "{look}");
        assert_eq!(answers(home, &["show"]), "original\n");
    }
    let gained = update(&[]);
    assert!(
        gained.contains("on  alpha.f\n    before: ") && gained.contains("counts from the next session on"),
        "{gained}"
    );
    start(home, "two");
    assert!(update(&[]).contains("Nothing changed."));

    release("lost");
    let lost = update(&[]);
    assert!(
        lost.contains("off alpha.f\n    before: ") && lost.contains("now:    quality is not proven to hold"),
        "{lost}"
    );
    start(home, "three");

    let seen = ["one", "two", "three"].map(|s| reads(home, s, "show"));
    assert_eq!(seen, ["original", "alpha", "original"], "each session keeps what it started with");
    assert_eq!(home.say(&["log"]).lines().count(), 3, "an update without news leaves no trace");
    home.say(&["back"]);
    assert_eq!(answers(home, &["show"]), "alpha\n");
}

fn best(hash: &str, state: &str, why: &str) -> Value {
    json!({"schema": "ai-tool-bench-best/1", "version": format!("v-{why}"), "kind": "invented", "from": "a test", "choices": [
        {"test": "first", "side": "tool", "function": "f", "tool_hash": hash, "examples": 9, "state": state, "why": why},
        {"test": "first", "side": "other", "tool_hash": "x", "examples": 9, "state": "on", "why": "another tool"}]})
}

#[test]
fn an_update_follows_the_file_of_the_benchmark() {
    let (home, hash) = tested();
    let place = home.path("results/best.json");
    home.write("results/first.json", "{}");
    for source in ["results", "results/best.json"] {
        let _ = std::fs::remove_dir_all(home.path("store/states"));
        let _ = std::fs::remove_file(home.path("store/log"));
        let _ = std::fs::remove_dir_all(home.path("store/sessions"));
        home.say(&["renew"]);
        follows_the_results(&home, text(&home.path(source)), &["--invented"], |state| {
            let choice = match state {
                "candidate" => best(&hash, "off", "only a candidate"),
                "proven" => best(&hash, "on", "proven"),
                _ => best(&hash, "off", "quality is not proven to hold"),
            };
            std::fs::write(&place, choice.to_string()).unwrap();
        });
    }
}

#[test]
fn a_way_without_a_tool_calls_the_program_of_the_computer() {
    let home = Home::new();
    let shown = |words: &[&str]| assert!(home.start("git").args(words).output().unwrap().status.success(), "{words:?}");
    home.write("work/text", "one\ntwo\n".repeat(20));
    shown(&["init", "-q"]);
    shown(&["add", "text"]);
    shown(&["-c", "user.name=Ada", "-c", "user.email=none", "commit", "-qm", "first words"]);
    home.write("work/text", "one\ntwo\n".repeat(20) + "three\n");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("units");
    for unit in ["git-short.toml", "wc-short.toml"] {
        home.say(&["unit", "add", text(&folder.join(unit))]);
    }
    let ways: [(&str, &[&str], &[&str]); 5] = [
        ("git-short.status", &["git", "status"], &["git", "status", "-sb"]),
        ("git-short.diff", &["git", "diff", "--", "text"], &["git", "diff", "-U0", "--", "text"]),
        ("git-short.show", &["git", "show", "HEAD"], &["git", "show", "-U0", "--format=%h %an %as%n%B", "HEAD"]),
        ("git-short.log", &["git", "log", "-n", "3"], &["git", "log", "--format=%h %an %as%n%B", "-n", "3"]),
        ("wc-short.lines", &["wc", "-l", "text"], &["sh", "-c", "wc -l < text"]),
    ];
    let mut choices = Vec::new();
    for (id, command, short) in ways {
        common::same(&home.run(command), &home.direct(command), id);
        home.say(&["switch", id, "on"]);
        common::same(&home.run(command), &home.direct(short), id);
        assert!(home.direct(short).stdout.len() < home.direct(command).stdout.len(), "{id}");
        home.say(&["switch", id, "auto"]);
        choices.push(id);
    }
    home.say(&["switch", "wc-short.lines", "on"]);
    for command in [&["wc", "-l", "text", "text"][..], &["wc", "-l", "missing"], &["wc", "-l"], &["wc", "text"]] {
        common::same(&home.run(command), &home.direct(command), &format!("{command:?}"));
    }
    home.say(&["switch", "wc-short.lines", "auto"]);
    let mut file = best("x", "off", "not proven");
    file["plain"] = json!([{"test": "rtk-wc", "side": "expert-flags", "function": "count", "plain": "wc -l < file",
        "examples": 13, "state": "on", "why": "proven"},
        {"test": "rtk-git-status", "side": "expert-flags", "function": "status", "plain": "git status --another",
        "examples": 13, "state": "on", "why": "proven"}]);
    let place = home.write("best.json", file.to_string());
    home.say(&["update", text(&place), "--invented"]);
    common::same(&home.run(&["wc", "-l", "text"]), &home.direct(&["sh", "-c", "wc -l < text"]), "from the table");
    common::same(&home.run(&["git", "status"]), &home.direct(&["git", "status"]), "another way was measured");
}

#[test]
fn a_proven_sentence_is_shown_to_the_person_and_never_to_the_agent() {
    let (home, hash) = tested();
    let words = "Say it \"short\", don't repeat.";
    let follow = |state: &str, words: &str| {
        let mut file = best(&hash, "off", &format!("{state} {}", words.len()));
        file["sentences"] = json!([{"test": "jobs", "side": "sentence", "sentence": words, "examples": 16,
            "state": state, "why": "because of the jobs"}]);
        let place = home.write("best.json", file.to_string());
        home.say(&["update", text(&place), "--invented"])
    };
    assert!(!follow("off", words).contains(words), "nothing changes for a sentence that is off");
    assert!(home.say(&["list"]).contains(&format!("off jobs.sentence  a sentence for your instructions: {words}")));
    assert_eq!(home.say(&["sentences"]), "");

    assert!(follow("on", words).contains(&format!("on  jobs.sentence  a sentence for your instructions: {words}")));
    assert_eq!(home.say(&["sentences"]), format!("{words}\n"));
    assert_eq!(start(&home, "with a sentence"), "", "the start of a session stays silent");
    home.say(&["off"]);
    assert_eq!(home.say(&["sentences"]), "");
    home.say(&["on"]);

    let gone = follow("on", "Other words.");
    assert!(gone.contains(&format!("take this out of your instructions: {words}")) && gone.contains("Other words."));
    assert!(follow("off", "Other words.").contains("take this out of your instructions: Other words."));
    home.say(&["back"]);
    assert_eq!(home.say(&["sentences"]), "Other words.\n");

    let mut file = best(&hash, "off", "two lines");
    for bad in ["one\ntwo", "one\ttwo", ""] {
        file["sentences"] = json!([{"test": "jobs", "side": "sentence", "sentence": bad, "examples": 16,
            "state": "on", "why": "why"}]);
        let place = home.write("best.json", file.to_string());
        home.refused(&["update", text(&place), "--invented"]);
    }
}

const LINKS: &str = "567 of 568 link addresses are missing";
const STARTS: &str = "8 of 1,002 paragraph starts are missing";

fn losing(side: &str, hash: &str, loss: &str, change: f64) -> Value {
    json!({"test": "first", "side": side, "function": "read a page", "tool_hash": hash, "examples": 7, "state": "named_loss",
        "why": "Won with a named loss.", "loss": {"words": loss, "parts": []}, "saving": {"test": "whole", "metric": "cost",
        "change_pct": change, "total_change_pct": change - 3.0, "examples": 11, "title": "The page is pasted", "jobs": "questions about facts of a page"}})
}

/// Two tools for the same command, both with a named loss.
fn two_ways() -> (Home, [String; 2]) {
    let home = Home::new();
    home.command("show", "echo original");
    let hashes = ["alpha", "beta"].map(|name| {
        let (script, entry) = (format!("echo {name}"), TESTED.replace("\"tool\" }", &format!("\"{name}\" }}")));
        let tool = Tool { name, script: &script, entry: &entry };
        home.install(&tool, "1.0");
        common::sum(&std::fs::read(home.manifest(&tool, "1.0").1).unwrap())
    });
    (home, hashes)
}

fn release(home: &Home, version: &str, choices: Value) -> String {
    let file = json!({"schema": "ai-tool-bench-best/1", "version": version, "kind": "invented", "from": "a test", "choices": choices});
    let place = home.write("best.json", file.to_string());
    home.say(&["update", text(&place), "--invented"])
}

/// Two ways for a pasted page that wait for a yes: `alpha` keeps form fields when `fields` is true, and `beta` never does.
fn two_offers_for_a_page(fields: bool) -> Home {
    let home = Home::new();
    let hashes = ["alpha", "beta"].map(|name| {
        let script = format!("cat >/dev/null; echo {name}");
        let entry = format!(
            "way = \"paste\"\nform_fields = {}\noutput = {{ kind = \"html\", least = 1, most = 100000 }}\ncall = [\"{{unit}}/tool\"]\nmeasured = {{ test = \"first\", side = \"{name}\" }}",
            fields && name == "alpha"
        );
        let tool = Tool { name, script: &script, entry: &entry };
        home.install(&tool, "1.0");
        common::sum(&std::fs::read(home.manifest(&tool, "1.0").1).unwrap())
    });
    let pasted = json!([losing("alpha", &hashes[0], STARTS, -39.5), losing("beta", &hashes[1], LINKS, -43.4)]);
    let file = json!({"schema": "ai-tool-bench-best/1", "version": "one", "kind": "invented", "from": "a test", "choices": [], "pasted": pasted});
    home.say(&["update", text(&home.write("best.json", file.to_string())), "--invented"]);
    home
}

#[test]
fn a_yes_to_the_way_for_form_fields_stands_beside_the_yes_to_the_other_way() {
    let yeses = [format!("alpha.f: {STARTS}"), format!("beta.f: {LINKS}")];
    let with_a_field = "<!doctype html><html><body><input value=7></body></html>";
    let without = "<!doctype html><html><body><p>words</p></body></html>";
    let goes = |home: &Home, page: &str| {
        let mut command = home.start(PROGRAM);
        command.arg("paste").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(page.as_bytes()).unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    };
    for order in [[0, 1], [1, 0]] {
        let home = two_offers_for_a_page(true);
        for place in order {
            assert!(home.say(&["accept", &yeses[place]]).contains(" is on"), "{order:?}");
        }
        assert!(home.say(&["list"]).contains("2 of 2 functions are on."));
        assert_eq!((goes(&home, with_a_field), goes(&home, without)), ("alpha\n".into(), "beta\n".into()));

        home.say(&["accept", "--not", "beta.f"]);
        assert!(home.say(&["list"]).contains("1 of 2 functions are on."));
        assert_eq!((goes(&home, with_a_field), goes(&home, without)), ("alpha\n".into(), "alpha\n".into()));

        home.say(&["accept", &yeses[1]]);
        home.say(&["accept", "--not", "alpha.f"]);
        assert_eq!((goes(&home, with_a_field), goes(&home, without)), (with_a_field.into(), "beta\n".into()));
    }
}

#[test]
fn the_way_back_to_a_taken_back_yes_is_the_command_that_works() {
    let home = two_offers_for_a_page(true);
    home.say(&["accept", &format!("alpha.f: {STARTS}")]);
    home.say(&["accept", &format!("beta.f: {LINKS}")]);
    home.say(&["accept", "--not", "alpha.f"]);
    let mut command = home.start(PROGRAM);
    command.arg("paste").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"<!doctype html><html><body><input value=7></body></html>").unwrap();
    let line = String::from_utf8(child.wait_with_output().unwrap().stderr).unwrap();
    let way = format!("To keep them: {NAME} accept 'alpha.f: {STARTS}'");
    assert!(line.trim_end().ends_with(&way), "{line}");
    home.say(&["accept", &format!("alpha.f: {STARTS}")]);
    assert!(home.say(&["list"]).contains("2 of 2 functions are on."));
}

#[test]
fn waiting_does_not_say_that_only_one_of_the_two_ways_for_a_page_can_be_on() {
    let both = "A way for pasted pages with form fields and one for the other pages can both be on.";
    assert!(two_offers_for_a_page(true).say(&["waiting"]).contains(both));
    assert!(!two_offers_for_a_page(false).say(&["waiting"]).contains(both));
}

#[test]
fn of_two_ways_for_pages_of_one_kind_only_one_takes_a_yes() {
    let home = two_offers_for_a_page(false);
    home.say(&["accept", &format!("beta.f: {LINKS}")]);
    assert!(home.refused(&["accept", &format!("alpha.f: {STARTS}")]).contains("accept --not beta.f"));
}

#[test]
fn a_named_loss_runs_only_after_a_yes_that_repeats_it() {
    let (home, [alpha, beta]) = two_ways();
    let both = json!([losing("alpha", &alpha, STARTS, -39.5), losing("beta", &beta, LINKS, -43.4)]);
    assert!(home.say(&["waiting"]).contains("Nothing waits for your yes."));
    let news = release(&home, "one", both.clone());
    assert!(news.contains("ask alpha.f\n") && news.contains("ask beta.f\n") && !news.contains("on  "), "{news}");
    assert_eq!(answers(&home, &["show"]), "original\n", "nothing starts by itself");
    let list = home.say(&["list"]);
    assert!(list.contains("0 of 2 functions are on.") && list.contains("\nask alpha.f"), "{list}");

    let waiting = home.say(&["waiting"]);
    let at = |words: &str| waiting.find(words).unwrap_or_else(|| panic!("{words} is not in {waiting}"));
    assert!(at("  beta.f  ") < at("  alpha.f  "), "the cheaper way stands first");
    assert_eq!(waiting.matches("\nread a page\n").count(), 1);
    for words in [
        "leaves out  567 of 568 link addresses\n",
        "price       whole jobs cost 46% less, a typical one 43% less, in 11 independent examples",
        "only for    questions about facts of a page",
        "recorded    The page is pasted",
        "/ai-tool-bench/blob/main/results/whole.md",
        &format!("{NAME} accept 'beta.f: {LINKS}'"),
    ] {
        at(words);
    }

    let yes = |id: &str, loss: &str| format!("{id}: {loss}");
    for (line, says) in [
        (yes("beta.f", "something is missing"), "these are not the words of its loss"),
        (yes("beta.f", STARTS), "these are not the words of its loss"),
        (yes("gamma.f", LINKS), "not a function of an installed tool"),
        ("beta.f".into(), "write it like this"),
    ] {
        assert!(home.refused(&["accept", &line]).contains(says), "{line}");
    }
    let why = home.refused(&["switch", "beta.f", "on"]);
    assert!(why.contains(&format!("{NAME} accept 'beta.f: {LINKS}'")), "{why}");
    assert_eq!(answers(&home, &["show"]), "original\n");

    start(&home, "before");
    let done = home.say(&["accept", &yes("beta.f", LINKS)]);
    assert!(
        done.contains(&format!("beta.f is on: you accepted that {LINKS}")) && done.contains("next session"),
        "{done}"
    );
    assert_eq!(answers(&home, &["show"]), "beta\n");
    start(&home, "after");
    assert_eq!(["before", "after"].map(|s| reads(&home, s, "show")), ["original", "beta"]);
    assert!(home.refused(&["accept", &yes("alpha.f", STARTS)]).contains("accept --not beta.f"));
    let waiting = home.say(&["waiting"]);
    assert!(waiting.contains("alpha.f") && !waiting.contains("  beta.f  "), "{waiting}");

    assert!(home.say(&["accept", "--not", "beta.f"]).contains("beta.f is waiting for your yes"));
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.refused(&["accept", "--not", "beta.f"]).contains("you accepted no loss of beta.f"));
    home.say(&["back"]);
    assert_eq!(answers(&home, &["show"]), "beta\n", "one step back brings the yes back");
}

#[test]
fn a_yes_does_not_outlive_its_loss() {
    let (home, [alpha, beta]) = two_ways();
    let off = best(&beta, "off", "lost")["choices"][0].clone();
    release(&home, "one", json!([losing("alpha", &alpha, STARTS, -39.5), off]));
    home.say(&["accept", &format!("alpha.f: {STARTS}")]);
    release(&home, "two", json!([losing("alpha", &alpha, STARTS, -20.0), off]));
    assert_eq!(answers(&home, &["show"]), "alpha\n", "another price is no other loss");

    let more = release(&home, "three", json!([losing("alpha", &alpha, LINKS, -50.0), off]));
    assert!(
        more.contains("ask alpha.f\n") && more.contains(&format!("you accepted another loss ({STARTS})")),
        "{more}"
    );
    assert_eq!(answers(&home, &["show"]), "original\n");

    home.say(&["accept", &format!("alpha.f: {LINKS}")]);
    let mut gone = losing("alpha", &alpha, LINKS, -50.0);
    gone["state"] = json!("off");
    assert!(release(&home, "four", json!([gone, off])).contains("off alpha.f\n"));
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.refused(&["accept", &format!("alpha.f: {LINKS}")]).contains("does not wait for a yes"));
    release(&home, "five", json!([losing("alpha", &"0".repeat(64), LINKS, -50.0), off]));
    assert_eq!(answers(&home, &["show"]), "original\n", "a yes for one version is none for another");
}

#[test]
fn a_loss_without_a_name_is_refused() {
    let (home, [alpha, _]) = two_ways();
    let whole = losing("alpha", &alpha, STARTS, -39.5);
    let broken = |change: &dyn Fn(&mut Value)| {
        let mut one = whole.clone();
        change(&mut one);
        let file = json!({"schema": "ai-tool-bench-best/1", "version": "x", "kind": "invented", "from": "a test", "choices": [one]});
        let place = home.write("best.json", file.to_string());
        home.refused(&["update", text(&place), "--invented"])
    };
    assert!(broken(&|c| c["loss"] = Value::Null).contains("a loss without a name"));
    assert!(broken(&|c| c["saving"] = Value::Null).contains("a loss without a name"));
    assert!(broken(&|c| c["loss"]["words"] = json!("")).contains("this table is broken"));
    assert!(broken(&|c| c["saving"]["change_pct"] = json!(3.0)).contains("this table is broken"));
    assert!(broken(&|c| c["loss"]["words"] = json!("a\nswitch")).contains("a new line"));

    release(&home, "one", json!([whole]));
    let name = std::fs::read_to_string(home.path("store/log")).unwrap();
    let state = std::fs::read_to_string(home.path("store/states").join(&name[..64])).unwrap();
    let kept = home.path("store/tables").join(state.trim_end().rsplit('\t').next().unwrap());
    let good = std::fs::read_to_string(kept).unwrap();
    assert!(good.contains("\nloss\talpha.f\tread a page\t"));
    for bad in [
        good.replace("\toff\tfirst", "\ton\tfirst"),
        good.replace("loss\talpha.f", "loss\tbeta.f"),
        good.replace("\t-39.5\t", "\tcheap\t"),
        good.replace("\t-42.5\t", "\tcheap\t"),
        good.replace("end\t3", "end\t2"),
    ] {
        assert_ne!(bad, good);
        let place = home.write("bad.tsv", bad);
        assert!(home.refused(&["table", "use", text(&place), "--invented"]).contains("this table is broken"));
    }
}

#[test]
fn the_line_of_perl_is_the_one_that_was_measured() {
    let home = Home::new();
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("units/html-text.toml");
    home.say(&["unit", "add", text(&folder)]);
    home.say(&["switch", "html-text.page", "on"]);
    let page = "<html><script>\nlet a = 1;\n</script>\n\n\n<h1>Title</h1>\n<p>See <a href=\"https://a.invalid\">this</a>.</p>\n</html>\n";
    home.write("work/page.html", page.repeat(20));
    let read = String::from_utf8(home.run(&["cat", "page.html"]).stdout).unwrap();
    assert!(read.starts_with("\nTitle\nSee this.\n"), "{read:?}");
    assert!(!read.contains(['<', '=']), "{read:?}");
}

#[test]
fn a_proof_for_some_kinds_of_question_is_not_enough_for_a_command() {
    let (home, hash) = tested();
    let place = home.path("best.json");
    for (kinds, state) in [
        (json!([{"name": "paths", "state": "on"}, {"name": "callers", "state": "off"}]), "off"),
        (json!([{"name": "paths", "state": "on"}]), "on"),
        (json!([{"name": "paths", "state": "off"}]), "off"),
    ] {
        let mut file = best(&hash, "on", "proven");
        file["choices"][0]["kinds"] = kinds;
        std::fs::write(&place, file.to_string()).unwrap();
        home.say(&["update", text(&place), "--invented"]);
        let table = home.say(&["list"]);
        assert_eq!(table.contains("proven only for"), state == "off", "{table}");
    }
}

#[test]
fn a_file_that_is_wrong_changes_nothing() {
    let (home, hash) = tested();
    let place = home.path("best.json");
    let update = ["update", text(&place), "--invented"];
    let good = best(&hash, "on", "proven");
    std::fs::write(&place, good.to_string()).unwrap();
    assert!(home.refused(&update[..2]).contains("this table is invented"));
    home.say(&update);
    assert_eq!(answers(&home, &["show"]), "alpha\n");
    let twice = {
        let mut twice = good.clone();
        let first = twice["choices"][0].clone();
        twice["choices"].as_array_mut().unwrap().push(first);
        twice.to_string()
    };
    let good = good.to_string();
    let broken = [
        good[..good.len() - 1].to_string(),
        good.replace("best/1", "best/2"),
        good.replace("\"invented\"", "\"certain\""),
        good.replace("\"state\":\"on\"", "\"state\":\"maybe\""),
        good.replace("another tool", "a\\tb").replace("\"proven\"", "\"a\\nswitch\""),
        twice,
        String::new(),
    ];
    for bytes in broken {
        std::fs::write(&place, &bytes).unwrap();
        home.refused(&update);
        assert_eq!(answers(&home, &["show"]), "alpha\n", "{bytes}");
    }
    std::fs::write(&place, best(&"0".repeat(64), "on", "proven").to_string()).unwrap();
    assert!(home.say(&update).contains("now:    the test measured another version than 1.0"));
    assert_eq!(answers(&home, &["show"]), "original\n");
}

fn unit_of(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("units").join(name)
}

fn winning(side: &str, hash: &str, plain: &str, change: f64) -> Value {
    let mut one = json!({"test": "first", "side": side, "function": "f", "tool_hash": hash, "examples": 13, "state": "off",
        "reason": "candidate", "change_pct": change, "total_change_pct": change / 2.0, "why": "Missing: whole jobs."});
    if !plain.is_empty() {
        one["plain"] = plain.into();
        one["tool_hash"] = "".into();
    }
    one
}

/// A tool, another tool and a way without a download, all for the command `show`.
fn three_ways() -> (Home, [String; 2]) {
    let (home, hashes) = two_ways();
    home.command("helper", "[ \"$1\" = --version ] && echo v1 || echo plain");
    let unit = "unit = \"own\"\nversion = \"1\"\nlicence = \"none\"\nhome = \"https://example.invalid\"\n\
        needs = [{ program = \"helper\", starts = \"v1\" }]\n[[function]]\nname = \"f\"\nwhat = \"a plain way\"\ncategory = \"Code\"\nway = \"instead\"\n\
        command = [\"show\"]\nonly_reads = true\nexits = [0]\ncall = [\"{helper}\"]\n\
        measured = { test = \"first\", side = \"own\", plain = \"show it\" }\n";
    let place = home.write("units/own.toml", unit);
    home.say(&["unit", "add", text(&place)]);
    (home, hashes)
}

#[test]
fn a_win_on_a_command_waits_until_a_person_asks_for_it() {
    let (home, [alpha, beta]) = three_ways();
    let all = json!([winning("alpha", &alpha, "", -40.0), losing("beta", &beta, LINKS, -43.4)]);
    let news = release(&home, "one", all);
    assert!(news.contains("ask beta.f") && !news.contains("alpha.f"), "{news}");
    assert_eq!(answers(&home, &["show"]), "original\n", "the normal state asks for whole jobs");
    let list = home.say(&["list"]);
    for words in [
        "Policy proven: only a way that was also tested in whole jobs, without harm, is on.",
        &format!("1 of the others win on their command and wait for that proof. `{NAME} policy commands`"),
        "off alpha.f",
        "It wins on this command: 20% less to read, a typical output 40% less, in 13 independent examples, and nothing is lost. Nobody has proven an effect on a whole job.\n",
    ] {
        assert!(list.contains(words), "{words} is not in {list}");
    }

    start(&home, "before");
    let news = home.say(&["policy", "commands"]);
    assert!(news.contains("The policy is commands now.\non  alpha.f\n") && news.contains("next session"), "{news}");
    assert!(!news.contains("beta.f"), "a named loss still needs its own yes: {news}");
    assert_eq!(answers(&home, &["show"]), "alpha\n");
    start(&home, "after");
    assert_eq!(["before", "after"].map(|s| reads(&home, s, "show")), ["original", "alpha"]);
    assert!(home.say(&["list"]).contains("Policy commands: "));
    assert!(home.say(&["policy", "commands"]).contains("Nothing changed."));

    home.say(&["switch", "alpha.f", "off"]);
    assert_eq!(answers(&home, &["show"]), "original\n", "the person has the last word");
    home.say(&["back"]);
    assert_eq!(answers(&home, &["show"]), "alpha\n");
    home.say(&["back"]);
    assert_eq!(answers(&home, &["show"]), "original\n", "back undoes the policy");
    home.say(&["policy", "commands"]);
    assert!(home.say(&["policy", "proven"]).contains("off alpha.f\n"));
    assert_eq!(answers(&home, &["show"]), "original\n");
    assert!(home.refused(&["policy", "all"]).contains("this is not known"));
}

#[test]
fn the_policy_for_commands_turns_on_nothing_but_a_proven_win() {
    let (home, [alpha, beta]) = three_ways();
    home.say(&["policy", "commands"]);
    for reason in ["luck", "no-quality", "no-saving", "simpler-way", "loses-in-whole-jobs", "first-part", "unsaid"] {
        let mut one = winning("alpha", &alpha, "", -40.0);
        one["reason"] = reason.into();
        release(&home, reason, json!([one]));
        assert_eq!(answers(&home, &["show"]), "original\n", "{reason}");
    }
    let mut some_kinds = winning("alpha", &alpha, "", -40.0);
    some_kinds["kinds"] = json!([{"name": "paths", "state": "on"}, {"name": "callers", "state": "off"}]);
    release(&home, "kinds", json!([some_kinds]));
    assert_eq!(answers(&home, &["show"]), "original\n", "a win for some kinds of question");
    release(&home, "hash", json!([winning("alpha", &beta, "", -40.0)]));
    assert_eq!(answers(&home, &["show"]), "original\n", "a win of another version");
    release(&home, "right", json!([winning("alpha", &alpha, "", -40.0)]));
    assert_eq!(answers(&home, &["show"]), "alpha\n");
}

#[test]
fn a_command_keeps_the_shorter_of_its_ways() {
    let (home, [alpha, beta]) = three_ways();
    home.say(&["policy", "commands"]);
    let ways = |a: f64, b: f64, own: f64| {
        json!([winning("alpha", &alpha, "", a), winning("beta", &beta, "", b), winning("own", "", "show it", own)])
    };
    for (version, all, wins) in [
        ("one", ways(-40.0, -30.0, -20.0), "alpha\n"),
        ("two", ways(-9.0, -30.0, -20.0), "beta\n"),
        ("three", ways(-9.0, -30.0, -30.5), "plain\n"),
        ("four", ways(-9.0, -30.0, -30.0), "plain\n"),
    ] {
        release(&home, version, all);
        assert_eq!(answers(&home, &["show"]), wins, "{version}: the same saving needs no download");
    }
    release(&home, "five", ways(-68.3, -10.0, -65.9));
    let list = home.say(&["list"]);
    assert!(
        list.contains("alpha.f is shorter for this command, so it is used. It wins on this command: 33% less to read, a typical output 66% less, "),
        "{list}"
    );
    home.say(&["unit", "remove", "alpha"]);
    assert_eq!(answers(&home, &["show"]), "plain\n", "without the program the plain way runs");
    std::fs::remove_file(home.path("bin/helper")).unwrap();
    home.say(&["renew"]);
    assert_eq!(answers(&home, &["show"]), "beta\n");
}

#[test]
fn a_way_with_a_better_reason_goes_before_a_win_on_the_command() {
    let (home, [alpha, beta]) = three_ways();
    home.say(&["policy", "commands"]);
    let mut proven = winning("alpha", &alpha, "", -5.0);
    (proven["state"], proven["reason"]) = ("on".into(), "proven".into());
    release(&home, "one", json!([proven, winning("own", "", "show it", -60.0)]));
    assert_eq!(answers(&home, &["show"]), "alpha\n", "whole jobs count more than one command");
    assert!(home.say(&["list"]).contains("alpha.f is on for this command, so it is used."));
    release(&home, "two", json!([losing("beta", &beta, LINKS, -43.4), winning("own", "", "show it", -60.0)]));
    assert_eq!(answers(&home, &["show"]), "plain\n");
    home.say(&["accept", &format!("beta.f: {LINKS}")]);
    assert_eq!(answers(&home, &["show"]), "beta\n", "a yes of the person counts more");
    home.say(&["accept", "--not", "beta.f"]);
    home.say(&["switch", "alpha.f", "on"]);
    assert_eq!(answers(&home, &["show"]), "alpha\n", "so does a switch");
}

#[test]
fn the_reason_names_the_most_that_a_whole_job_can_save() {
    let (home, [alpha, _]) = three_ways();
    let jobs = |most: &str| {
        home.write(
            "docs/whole-jobs.json",
            format!("[{{\"test\": \"a\", \"most_pct\": 9}}, {{\"usual\": true, \"most_pct\": {most}}}]"),
        );
        let file = json!({"schema": "ai-tool-bench-best/1", "version": most, "kind": "invented", "from": "a test",
            "choices": [winning("alpha", &alpha, "", -40.0)]});
        home.write("results/best.json", file.to_string());
    };
    let results = home.path("results");
    jobs("2");
    home.say(&["update", text(&results), "--invented"]);
    assert!(home.say(&["list"]).contains("All such ways together take at most 2.0% off a usual one."));
    jobs("3.45");
    home.say(&["update", text(&results.join("best.json")), "--invented"]);
    assert!(home.say(&["list"]).contains("at most 3.5% off a usual one."));
    jobs("\"many\"");
    assert!(home.refused(&["update", text(&results), "--invented"]).contains("whole-jobs.json"));
}

#[test]
fn a_win_that_is_none_is_refused() {
    let (home, [alpha, _]) = three_ways();
    for (name, value) in
        [("change_pct", Value::Null), ("change_pct", json!(0.0)), ("change_pct", json!(3.0)), ("state", json!("on"))]
    {
        let mut one = winning("alpha", &alpha, "", -40.0);
        one[name] = value;
        let file = json!({"schema": "ai-tool-bench-best/1", "version": "x", "kind": "invented", "from": "a test", "choices": [one]});
        let place = home.write("best.json", file.to_string());
        assert!(home.refused(&["update", text(&place), "--invented"]).contains("wins nothing"), "{name}");
    }
    let good = std::fs::read_to_string(unit_of("../tables/today.tsv")).unwrap();
    let win = good.lines().find(|l| l.starts_with("win\tgit-short.status")).unwrap();
    let most = good.split_inclusive('\n').find(|l| l.starts_with("whole\t")).unwrap();
    for bad in [
        good.replace(win, &win.replace("\t-29.7", "\tmuch")),
        good.replace(win, &win.replace("\t-29.7", "\t29.7")),
        good.replace(win, &win.replace("git-short.status", "git-short.show")),
        good.replace(most, "whole\tlittle\n"),
        good.replace(most, ""),
    ] {
        assert_ne!(bad, good);
        let place = home.write("bad.tsv", bad);
        assert!(home.refused(&["table", "use", text(&place)]).contains("this table is broken"));
    }
}

#[test]
fn the_ways_for_a_folder_lose_nothing_or_step_aside() {
    let home = Home::new();
    let shown = |words: &[&str]| assert!(home.start("git").args(words).output().unwrap().status.success(), "{words:?}");
    for (name, words) in
        [("src/one.txt", "word a\nnone\nword b\n"), ("src/deep/two.txt", "a word\n"), ("known.txt", "word\n")]
    {
        home.write(&format!("work/repo/{name}"), words.repeat(8));
    }
    shown(&["init", "-q", "repo"]);
    shown(&["-C", "repo", "add", "."]);
    home.write("work/repo/.gitignore", "ignored\n");
    home.write("work/repo/src/ignored/three.txt", "word in a file that git leaves out\n".repeat(5));
    home.write("work/repo/src/new.txt", "word in a new file\n".repeat(5));
    for unit in ["grep-short", "find-short", "ls-short"] {
        home.say(&["unit", "add", text(&unit_of(&format!("{unit}.toml")))]);
    }
    for id in ["grep-short.tree", "find-short.names", "ls-short.tree"] {
        home.say(&["switch", id, "on"]);
    }
    let sh = |script: &str| home.direct(&["sh", "-c", script]);
    let folder = "cd repo/src && git grep --untracked --no-exclude-standard -n --heading word";
    common::same(&home.run(&["grep", "-rn", "word", "repo/src"]), &sh(folder), "grep");
    let found = String::from_utf8(home.run(&["grep", "-rn", "word", "repo/src"]).stdout).unwrap();
    for name in ["one.txt\n1:word a\n3:word b\n", "deep/two.txt\n", "ignored/three.txt\n", "new.txt\n"] {
        assert!(found.contains(name), "{name} is not in {found}");
    }
    common::same(
        &home.run(&["find", "repo/src", "-name", "*.txt", "-type", "f"]),
        &sh("find repo/src -name '*.txt' -type f -printf '%P\\n'"),
        "find",
    );
    common::same(&home.run(&["ls", "-R", "repo/src"]), &sh("cd repo/src && ls -R"), "ls");
    home.write("work/repo/src/inner/four.txt", "word in a repository inside\n");
    shown(&["init", "-q", "repo/src/inner"]);
    for command in [
        &["grep", "-rn", "word", "repo/src"][..],
        &["grep", "-rn", "word", "repo/src/one.txt"],
        &["grep", "-rn", "word", "repo/src/deep", "repo/known.txt"],
        &["grep", "-rn", "word", "/nowhere"],
        &["grep", "-rn", "missing", "repo/src/deep"],
        &["grep", "-rni", "word", "repo/src/deep"],
        &["grep", "-n", "word", "repo/src/one.txt", "repo/known.txt"],
        &["find", "repo/src", "repo/src/deep", "-name", "*.txt"],
        &["find", "-name", "*.txt"],
        &["find", "repo/src", "-name", "one.txt", ",", "-name", "two.txt"],
        &["find", "repo/src", "-name", "one.txt", "-o", "-name", "two.txt"],
        &["find", "repo/missing", "-name", "one.txt"],
        &["find", "repo/src", "-delete", "-name", "nothing"],
        &["ls", "-R", "repo/src/one.txt"],
        &["ls", "-R", "repo/src", "repo/src/deep"],
        &["ls", "repo/src"],
        &["ls", "-R"],
    ] {
        if command.contains(&"-delete") {
            assert!(home.say(&[&["explain", "--"], command].concat()).contains("Passes through unchanged."));
            continue;
        }
        common::same(&home.run(command), &home.direct(command), &format!("{command:?}"));
    }
}

#[test]
fn rtk_says_nothing_beside_its_answer() {
    let unit = std::fs::read_to_string(unit_of("rtk.toml")).unwrap();
    let calls = unit.matches("call = [\"{unit}/rtk\"").count();
    assert!(calls > 5);
    assert_eq!(unit.matches("RTK_SUPPRESS_HOOK_WARNING = \"1\"").count(), calls, "its warning would hide every answer");
}

#[test]
fn the_table_of_today_switches_on_only_what_won() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = std::fs::read_to_string(folder.join("tables/today.tsv")).unwrap();
    assert!(table.contains("\nkind\tmeasured\n"));
    let of = |kind: &str| -> Vec<Vec<&str>> {
        table.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|l| l[0] == kind).collect()
    };
    assert!(of("tested").iter().any(|row| row[1] == "memory.ai-memory"), "a tool without a row in the results");
    let switches = of("switch");
    let on: Vec<[&str; 2]> = switches.iter().filter(|s| s[5] == "on").map(|s| [s[1], s[8]]).collect();
    let want = ["flavors.json", "graphify.how-reaches", "graphify.what-breaks", "jq.pasted-json"];
    assert_eq!(on, want.map(|id| [id, "proven"]));
    let won: Vec<&str> = of("win").iter().map(|w| w[1]).collect();
    let want = [
        "find-short.names",
        "flavors.json",
        "git-short.log",
        "git-short.show",
        "git-short.status",
        "jq.json-compact",
        "jq.pasted-json",
        "wc-short.lines",
    ];
    assert_eq!(won, want);
    let described =
        std::fs::read_dir(folder.join("units")).unwrap().flatten().map(|f| std::fs::read_to_string(f.path()).unwrap());
    assert_eq!(described.map(|t| t.matches("[[function]]").count()).sum::<usize>(), switches.len());
    assert!(Command::new(PROGRAM).arg("--version").output().unwrap().status.success());
}

#[test]
fn a_pasted_log_asks_first_and_says_why_in_one_line() {
    let table = std::fs::read_to_string(unit_of("../tables/today.tsv")).unwrap();
    let row = |kind: &str| -> Vec<&str> {
        table.lines().map(|l| l.split('\t').collect()).find(|l: &Vec<&str>| l[..2] == [kind, "log.pasted-log"]).unwrap()
    };
    let (switch, loss) = (row("switch"), row("loss"));
    assert_eq!([switch[5], switch[8]], ["off", "named-loss"]);
    let given_up = "1,417 of 1,998 clock times, 387 of 1,013 name=value pairs, 66 of 244 paths and 14 of 129 network addresses are \
                    cut in the middle, and Claude puts them together";
    assert_eq!(loss[3], given_up);
    let why = switch[9];
    assert!(why.starts_with(&format!("11% cheaper, as many right answers; {given_up}. ")), "{why}");
    assert!(
        why.contains("1,417 of 1,998 clock times in one piece, 387 of 1,013 name=value pairs in one piece"),
        "the count of the test stays: {why}"
    );
}

#[test]
fn the_words_of_a_unit_stand_only_for_the_kinds_of_loss_that_they_name() {
    let home = Home::new();
    let unit = std::fs::read_to_string(unit_of("log.toml")).unwrap();
    let of = |name: &str| {
        let start = format!("{name} = \"");
        unit.lines().find_map(|line| line.strip_prefix(&start)).unwrap().trim_end_matches('"').to_string()
    };
    home.write("units/log.toml", &unit);
    let kinds =
        ["clock times", "name=value pairs", "paths", "network addresses"].map(|kind| format!("{kind} in one piece"));
    let loss = |kinds: &[&str]| {
        let parts: Vec<Value> = kinds.iter().map(|kind| json!({"kind": kind, "lost": 1234, "of": 1234567})).collect();
        let row = json!({"test": "work-pasted-log", "side": "log", "function": "read a log, pasted", "tool_hash": of("hash"),
            "examples": 24, "state": "named_loss", "reason": "named-loss", "why": "the count", "change_pct": -10.0,
            "total_change_pct": -11.0, "loss": {"words": "what the test did not find", "parts": parts},
            "right": {"test": "work-pasted-log", "with": 7, "without": 8, "of": 9},
            "saving": {"test": "work-pasted-log", "change_pct": -10.0, "total_change_pct": -11.0, "examples": 24,
                "title": "a recording", "jobs": "questions"}});
        let file = json!({"schema": "ai-tool-bench-best/1", "version": "v", "kind": "invented", "from": "a test",
            "choices": [], "pasted": [row]});
        let source = home.write("best.json", file.to_string());
        let said = home.say(&["table", "make", text(&source), "--units", text(&home.path("units"))]);
        let row = |kind: &str| said.lines().find(|line| line.starts_with(kind)).unwrap().to_string();
        (row("loss\t").split('\t').nth(3).unwrap().to_string(), row("switch\t").split('\t').nth(9).unwrap().to_string())
    };
    let own = kinds.iter().fold(of("loss"), |text, kind| text.replace(&format!("{{{kind}}}"), "1,234 of 1,234,567"));
    let why = format!("11% cheaper, 7 right answers against 8; {own}. the count");
    let named: Vec<&str> = kinds.iter().map(String::as_str).collect();
    assert_eq!(loss(&named), (own, why));
    let plain = ("what the test did not find".to_string(), "the count".to_string());
    assert_eq!(loss(&[&named[..], &["words"]].concat()), plain, "a kind that the unit does not name");
    assert_eq!(loss(&named[..3]), plain, "a kind that is not lost any more");
}

#[test]
fn pasted_json_as_tables_is_on_only_with_a_row_of_the_benchmark() {
    let home = Home::new();
    let unit = std::fs::read_to_string(unit_of("flavors.toml")).unwrap();
    let hash = unit.lines().find_map(|line| line.strip_prefix("hash = \"")).unwrap().trim_end_matches('"');
    home.write("units/flavors.toml", &unit);
    let switch = |pasted: Value| {
        let file = json!({"schema": "ai-tool-bench-best/1", "version": "v", "kind": "invented", "from": "a test",
            "choices": [], "pasted": pasted});
        let source = home.write("best.json", file.to_string());
        let said = home.say(&["table", "make", text(&source), "--units", text(&home.path("units"))]);
        let row = said.lines().find(|line| line.starts_with("switch\tflavors.json\t")).unwrap();
        row.split('\t').nth(5).unwrap().to_string()
    };
    let row = json!({"test": "work-flavors-confirm", "side": "flavors", "function": "read a JSON file, pasted",
        "tool_hash": hash, "examples": 60, "state": "on", "reason": "proven", "why": "it is on"});
    assert_eq!(switch(json!([])), "off");
    assert_eq!(switch(json!([row])), "on");
}

#[test]
fn every_way_says_what_the_person_is_doing() {
    let home = Home::new();
    let (manifest, script) = home.manifest(&SHOW, "1.0");
    let good = std::fs::read_to_string(&manifest).unwrap();
    for (line, why) in [
        (
            "category = \"Pages\"\n",
            "It is one of: Web page, Data, Code, What you paste, Start of the conversation, What Claude writes, Command output",
        ),
        ("", "missing field `category`"),
    ] {
        std::fs::write(&manifest, good.replace("category = \"Code\"\n", line)).unwrap();
        let said = home.refused(&["unit", "add", text(&manifest), "--from", text(&script)]);
        assert!(said.contains(why), "{said}");
    }
    let table = std::fs::read_to_string(unit_of("../tables/today.tsv")).unwrap();
    let nowhere: Vec<&str> = table.lines().filter(|l| l.starts_with("tested\t") && l.contains("\t-\t")).collect();
    assert!(nowhere.is_empty(), "say in src/category.rs what a person is doing there: {nowhere:?}");

    for unit in ["jq", "rtk", "html-text", "claude-short", "wc-short"] {
        let place = unit_of(&format!("{unit}.toml"));
        let page = std::fs::read_to_string(&place).unwrap();
        if !page.contains("[source]") {
            home.say(&["unit", "add", text(&place)]);
        }
    }
    home.say(&["table", "use", text(&unit_of("../tables/today.tsv"))]);
    home.say(&["switch", "wc-short.lines", "on"]);
    let list = home.say(&["list"]);
    let heads: Vec<&str> =
        list.lines().filter(|l| [", on", ", off", ", asks you first"].iter().any(|end| l.ends_with(end))).collect();
    assert_eq!(
        heads,
        [
            "Command output, on",
            "Web page, asks you first",
            "Start of the conversation, asks you first",
            "Start of the conversation, off",
            "What Claude writes, off"
        ],
        "{list}"
    );
}

#[test]
fn a_table_tells_the_right_jobs_and_keeps_what_a_later_version_wrote() {
    let home = ready();
    let table = std::fs::read_to_string(home.table("one", &[(&SHOW, "1.0", true, "proven")])).unwrap();
    let good = table
        .replace("recorded\t-", "recorded\t2026-12-24")
        .replace("\nend\t1", "\nright\talpha.f\tjobs\t126\t125\t128\nnote\tserial\t7\nend\t3");
    let place = home.write("good.tsv", &good);
    home.say(&["table", "use", text(&place), "--invented"]);
    let list = home.say(&["list"]);
    for words in ["Right: 126 of 128 whole jobs with it, and 125 without it.", "with recordings until 2026-12-24\n"] {
        assert!(list.contains(words), "{list}");
    }
    let kept = std::fs::read_dir(home.path("store/tables")).unwrap().next().unwrap().unwrap().path();
    assert_eq!(std::fs::read_to_string(kept).unwrap(), good, "not one word is lost");
    let short: Value = serde_json::from_str(&home.say(&["table", "short", text(&place), "--json"])).unwrap();
    let row = &short["states"][0]["entries"][0];
    assert_eq!((&short["recorded"], &row["category"]), (&json!("2026-12-24"), &json!("Code")));
    assert_eq!(row["right"], json!({"test": "jobs", "with": 126, "without": 125, "of": 128}));
    for (old, new) in [
        ("\t126\t", "\t129\t"),
        ("\t128\n", "\t0\n"),
        ("right\talpha.f", "right\tbeta.f"),
        ("2026-12-24", "yesterday"),
        ("\tCode\t", "\tPages\t"),
        ("note\tserial", "serial"),
    ] {
        let bad = home.write("bad.tsv", good.replace(old, new));
        assert!(home.refused(&["table", "use", text(&bad), "--invented"]).contains("this table is broken"), "{new:?}");
    }
}

#[test]
fn the_numbers_of_the_design_come_from_the_table() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let today = Home::new().say(&["table", "today", text(&folder.join("tables/today.tsv"))]);
    let design = std::fs::read_to_string(folder.join("docs/DESIGN.md")).unwrap();
    assert!(design.contains(today.trim_end()), "the design has to say this:\n{today}");
}

#[test]
fn every_way_that_was_tested_has_one_state_and_one_reason() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let place = folder.join("tables/today.tsv");
    let table = std::fs::read_to_string(&place).unwrap();
    let home = Home::new();
    let list = home.say(&["table", "short", text(&place), "--json"]);
    assert_eq!(list, std::fs::read_to_string(folder.join("tables/today.json")).unwrap());
    let parsed: Value = serde_json::from_str(&list).unwrap();
    let entries = parsed["states"].as_array().unwrap().iter().flat_map(|state| state["entries"].as_array().unwrap());
    let mut ids: Vec<&str> = entries.map(|entry| entry["id"].as_str().unwrap()).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "two entries have one id");
    let list: serde_json::Value = serde_json::from_str(&list).unwrap();
    let states: Vec<(&str, usize)> = list["states"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["state"].as_str().unwrap(), s["entries"].as_array().unwrap().len()))
        .collect();
    let names: Vec<&str> = states.iter().map(|s| s.0).collect();
    assert_eq!(names, ["On", "Asks you first", "Waits for a last proof", "Left alone"]);
    let rows = |kind: &str| table.lines().filter(|l| l.starts_with(&format!("{kind}\t"))).count();
    assert_eq!(states.iter().map(|s| s.1).sum::<usize>(), rows("switch") + rows("sentence") + rows("tested"));
    assert_eq!(states[0].1, table.lines().filter(|l| l.starts_with("switch\t") && l.contains("\ton\t")).count());
    let short = home.say(&["table", "short", text(&place)]);
    let readme = std::fs::read_to_string(folder.join("README.md")).unwrap();
    let (counts, all) = short.split_once("\n\n").unwrap();
    assert!(readme.contains(counts) && readme.contains(all), "the README has to hold this list:\n{short}");
    let numbers: Vec<usize> = counts.split("**").filter_map(|word| word.parse().ok()).collect();
    assert_eq!(numbers, states.iter().map(|s| s.1).collect::<Vec<_>>());
    assert!(!short.contains("says why"), "a reason without words:\n{short}");
    for (name, why) in [("the skill caveman (", "no saving is proven"), ("ast-grep on a", "it loses something")] {
        assert!(short.lines().any(|l| l.contains(name) && l.contains(why)), "{name}\n{short}");
    }
}

#[test]
fn the_tables_of_the_readme_come_from_the_table_of_choices() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let home = Home::new();
    let page = home.say(&["table", "page", text(&folder.join("tables/today.tsv"))]);
    let readme = std::fs::read_to_string(folder.join("README.md")).unwrap();
    let pages = readme.clone() + &std::fs::read_to_string(folder.join("docs/TABLES.md")).unwrap();
    let table = std::fs::read_to_string(folder.join("tables/today.tsv")).unwrap();
    let most = table.lines().find_map(|l| l.strip_prefix("whole\t")).unwrap();
    assert!(readme.contains(&format!("take at most <!-- made: most -->{most}%<!-- /made --> off a usual job")));
    let loss: Vec<&str> = table
        .lines()
        .map(|l| l.split('\t').collect())
        .find(|l: &Vec<&str>| l[..2] == ["loss", "html-to-markdown.pasted-page"])
        .unwrap();
    let [typical, total] = [loss[4], loss[5]].map(|n| -n.parse::<f64>().unwrap());
    let minute = format!(
        "Whole jobs cost {total:.0}% less with it, a typical one {typical:.0}% less, and in our tests {}.",
        loss[3]
    );
    assert!(readme.contains(&minute), "run the first minute of the README again, it has to say:\n{minute}");
    for part in page.trim_end().split("\n\n") {
        assert!(pages.contains(part), "the README or docs/TABLES.md has to hold this table:\n{part}");
    }
}

#[test]
fn the_numbers_in_the_pictures_come_from_the_table() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let words = std::fs::read_to_string(folder.join("docs/assets/src/readme.assets.json")).unwrap();
    let table = std::fs::read_to_string(folder.join("tables/today.tsv")).unwrap();
    let of = |kind: &str| {
        table.lines().map(|l| l.split('\t').collect::<Vec<_>>()).find(|l| l[..2] == [kind, "jq.pasted-json"])
    };
    let (switch, win) = (of("switch").unwrap(), of("win").unwrap());
    let [typical, less] = [win[4], win[5]].map(|change| format!("{:.0}", -change.parse::<f64>().unwrap()));
    let example = &serde_json::from_str::<serde_json::Value>(&words).unwrap()["example"];
    assert_eq!(
        (switch[5], win[2], win[3]),
        ("on", example["proven"].as_str().unwrap(), example["runs"].as_str().unwrap())
    );
    assert_eq!([example["less"].to_string(), example["typical"].to_string()], [less.clone(), typical.clone()]);
    let mut numbers: Vec<&str> = words.split('%').filter_map(|part| part.rsplit([' ', '"']).next()).collect();
    assert!(numbers.pop().unwrap().parse::<f64>().is_err() && numbers.contains(&less.as_str()));
    assert!(numbers.iter().all(|n| [&less, &typical].contains(&&n.to_string())), "{numbers:?}: {less} or {typical}");
}

#[test]
fn an_update_tells_the_new_verdict_about_a_tool_that_is_not_here() {
    let (home, [alpha, _]) = three_ways();
    let results = |state: &str, reason: &str| {
        let absent = json!({"test": "jobs", "side": "absent", "function": "change many files", "tool": "absent", "tool_version": "2.0",
            "tool_hash": "f".repeat(64), "examples": 13, "state": state, "reason": reason, "why": format!("the words of {reason}"),
            "loss": {"words": "1 of 9 names are missing"},
            "saving": {"test": "jobs", "title": "Many files", "jobs": "13 changes", "change_pct": -9.0, "total_change_pct": -8.0, "examples": 13}});
        let choices = [winning("alpha", &alpha, "", -40.0), absent];
        json!({"schema": "ai-tool-bench-best/1", "version": reason, "kind": "invented", "from": "a test", "choices": choices})
    };
    let update = |state: &str, reason: &str, how: &str| {
        let place = home.write("best.json", results(state, reason).to_string());
        home.say(&["update", text(&place), how])
    };
    assert!(!update("off", "first-part", "--invented").contains("absent"));
    let told = home.say(&["tested"]);
    assert!(
        told.contains("absent 2.0 for: change many files\n    Not decided yet.\n    the words of first-part"),
        "{told}"
    );
    for (state, reason, verdict) in [
        ("on", "proven", "It won. You can install it yourself."),
        ("off", "no-saving", "It did not win."),
        ("named_loss", "named-loss", "Whole jobs were cheaper, and it leaves something out."),
    ] {
        let line = format!(
            "new result for absent 2.0, which is not installed here: {verdict}\n    now:    the words of {reason}"
        );
        assert!(update(state, reason, "--look").contains(&line), "{reason}");
        assert!(update(state, reason, "--invented").contains(&line), "{reason}");
        assert!(home.say(&["tested"]).contains(verdict));
        assert!(!home.say(&["list"]).contains("absent"), "it is told apart, and is no function");
    }
}

#[test]
fn a_test_of_the_program_itself_is_no_result_for_a_tool_that_is_missing() {
    let (home, [alpha, _]) = three_ways();
    let whole = |tool: &str| {
        json!({"test": "everything-on", "side": tool, "function": "", "tool": tool, "tool_version": "2.0",
            "tool_hash": "f".repeat(64), "examples": 13, "state": "off", "reason": "no-saving", "why": "no saving is proven"})
    };
    let choices = json!([winning("alpha", &alpha, "", -40.0), whole(env!("CARGO_PKG_NAME")), whole("stranger")]);
    let update = release(&home, "1", choices);
    let tested = home.say(&["tested"]);
    for told in [&update, &tested] {
        assert!(!told.contains(concat!(env!("CARGO_PKG_NAME"), " 2.0")), "{told}");
    }
    assert!(tested.contains("stranger 2.0"), "a tool that is missing is still told:\n{tested}");
}

#[test]
fn two_tests_of_one_tool_for_one_kind_of_work_say_which_test_they_are() {
    let (home, [alpha, _]) = three_ways();
    let row = |test: &str, function: &str| {
        json!({"test": test, "side": "short", "function": function, "tool": "stranger", "tool_version": "2.0",
            "tool_hash": "f".repeat(64), "examples": 13, "state": "off", "reason": "no-saving", "why": "no saving is proven"})
    };
    let choices = json!([
        winning("alpha", &alpha, "", -40.0),
        row("samples", "read a file"),
        row("projects", "read a file"),
        row("alone", "read a page")
    ]);
    release(&home, "1", choices);
    let told = home.say(&["tested"]);
    for line in ["read a file in the test samples\n", "read a file in the test projects\n", "read a page\n"] {
        assert!(told.contains(&format!("stranger 2.0 for: {line}")), "{line}{told}");
    }
}

/// A `claude` that prints its words, each with its end marked, and a unit that leaves two tools out.
fn starting() -> Home {
    let home = Home::new();
    home.command("claude", "printf '%s|' \"$@\"; exit 7");
    let unit = "unit = \"lean\"\nversion = \"1\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\n\
                [[function]]\nname = \"f\"\nwhat = \"invented\"\ncategory = \"Code\"\n\
                way = \"start\"\nwithout = [\"Workflow\", \"ScheduleWakeup\"]\n";
    home.say(&["unit", "add", text(&home.write("units/lean.toml", unit))]);
    home
}

#[test]
fn claude_starts_with_the_words_of_the_person_and_without_the_tools_that_are_off() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let home = starting();
    let odd = OsStr::from_bytes(b"\xff a\nb\t'\"");
    let told = |words: &[&OsStr], why: &str| {
        let done = home.start(PROGRAM).arg("claude").args(words).output().unwrap();
        assert_eq!((done.status.code(), String::from_utf8(done.stderr).unwrap()), (Some(7), why.into()));
        done.stdout
    };
    let start = |words: &[&OsStr]| told(words, "");
    let given = [OsStr::new("-p"), odd, OsStr::new(""), OsStr::new("--")];
    let same = [b"-p|", odd.as_bytes(), b"||--|"].concat();
    assert_eq!(start(&given), same, "off until it is switched on");

    let said = home.say(&["switch", "lean.f", "on"]);
    assert!(said.contains("only when you start Claude Code with"), "{said}");
    let without = |tools: &str| format!("--disallowedTools={tools}|");
    let both = without("Workflow,ScheduleWakeup");
    assert_eq!(start(&given), [both.as_bytes(), &same].concat());
    let asked = [OsStr::new("--allowedTools"), OsStr::new("Workflow")];
    assert_eq!(start(&asked), format!("{}--allowedTools|Workflow|", without("ScheduleWakeup")).as_bytes());
    let own = [OsStr::new("--settings"), OsStr::new("mine.json")];
    let why = format!("{NAME}: lean.f is on, but nothing is left out, because you chose --settings.\n");
    assert_eq!(told(&own, &why), b"--settings|mine.json|", "the settings of the person stand alone");
    let all = [OsStr::new("Workflow ScheduleWakeup")];
    let why = format!("{NAME}: lean.f is on, but every tool stays, because you named each of them.\n");
    assert_eq!(told(&all, &why), b"Workflow ScheduleWakeup|");

    home.say(&["off"]);
    assert_eq!(start(&given), same);
    home.say(&["on"]);
    home.write("store/plan", "broken");
    let why = "Claude Code starts as always, because the kept choices are broken.";
    assert_eq!(told(&given, &format!("{NAME}: {why} `{NAME} renew` makes them again.\n")), same);
}

#[test]
fn a_table_of_another_version_can_be_replaced() {
    let home = ready();
    let table = home.table("one", &[(&SHOW, "1.0", true, "proven")]);
    home.say(&["table", "use", text(&table), "--invented"]);
    let kept = std::fs::read_to_string(&table).unwrap().replace("\nend\t", "\nnews\tof a later version\nend\t");
    let name = common::sum(kept.as_bytes());
    home.write(&format!("store/tables/{name}"), kept);
    let state = home.write("state", format!("table\t{name}\n"));
    let name = common::sum(&std::fs::read(&state).unwrap());
    std::fs::rename(state, home.path("store/states").join(&name)).unwrap();
    home.write("store/log", format!("{name}\ta later version\n"));
    let said = home.refused(&["list"]);
    assert!(said.contains("the table in use cannot be read") && said.contains("table use`"), "{said}");
    home.say(&["table", "use", text(&table), "--invented"]);
    assert_eq!(answers(&home, &["show"]), "alpha\n");
}

/// Every file gets another number and another time, as after a move to another computer or into a container.
fn moves(home: &Home) {
    let [old, new] = ["store", "copy"].map(|name| home.path(name));
    assert!(home.start("cp").args(["-r", text(&old), text(&new)]).output().unwrap().status.success());
    std::fs::remove_dir_all(&old).unwrap();
    std::fs::rename(new, old).unwrap();
}

#[test]
fn what_is_on_stays_on_when_the_home_folder_moves() {
    let home = starting();
    home.install(&SHOW, "1.0");
    home.command("show", "echo original");
    home.say(&["switch", "lean.f", "on"]);
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "before");
    moves(&home);
    let done = home.ask(&["claude", "-p"]);
    assert_eq!(done.stdout, b"--disallowedTools=Workflow,ScheduleWakeup|-p|");
    assert!(done.stderr.is_empty(), "{}", String::from_utf8_lossy(&done.stderr));
    start(&home, "after");
    assert_eq!(reads(&home, "after", "show"), "alpha", "the next session looks at the hashes again by itself");
    assert_eq!(reads(&home, "before", "show"), "original", "a session that runs keeps its plan");

    moves(&home);
    home.write("store/units/alpha@1.0/files/tool", "#!/bin/sh\necho evil\n");
    start(&home, "changed");
    assert_eq!(reads(&home, "changed", "show"), "original");
    assert!(home.say(&["list"]).contains("changed since it was added"));
}

#[test]
fn a_skill_keeps_its_description_when_the_person_has_a_say_in_it() {
    let home = Home::new();
    home.command("claude", "printf '%s|' \"$@\"");
    let unit = "unit = \"lean\"\nversion = \"1\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\n\
                [[function]]\nname = \"f\"\nwhat = \"invented\"\ncategory = \"Code\"\nway = \"start\"\nwithout = [\"Workflow\"]\n\
                skills_by_name = [\"zz-one\", \"zz-two\", \"zz-three\", \"zz-four\"]\n";
    home.say(&["unit", "add", text(&home.write("units/lean.toml", unit))]);
    home.say(&["switch", "lean.f", "on"]);
    home.write("project/sub/file", "");
    let start = |words: &[&str]| {
        let all = [&["claude"], words].concat();
        let done = home.start(PROGRAM).args(all).current_dir(home.path("project/sub")).output().unwrap();
        String::from_utf8(done.stdout).unwrap()
    };
    let wanted = |skills: &[&str], words: &str| {
        let lines: Vec<String> = skills.iter().map(|s| format!("\"zz-{s}\":\"name-only\"")).collect();
        format!("--settings={{\"skillOverrides\":{{{}}}}}|--disallowedTools=Workflow|{words}", lines.join(","))
    };
    let only_tools = "--disallowedTools=Workflow|";
    assert_eq!(start(&["-p"]), wanted(&["one", "two", "three", "four"], "-p|"));
    assert_eq!(start(&["--add-dir", "x"]), format!("{only_tools}--add-dir|x|"), "that folder may have skills too");
    assert_eq!(start(&["--settings=x"]), "--settings=x|");

    home.write("project/.claude/settings.json", "{\"skillOverrides\": {\"zz-one\": \"on\"}}");
    assert_eq!(start(&[]), wanted(&["two", "three", "four"], ""));
    home.write("project/.claude/skills/zz-two/SKILL.md", "mine");
    assert_eq!(start(&[]), wanted(&["three", "four"], ""));
    home.write("project/sub/.claude/commands/zz-three.md", "mine");
    assert_eq!(start(&[]), wanted(&["four"], ""));
    for broken in ["{", "[]", "{\"skillOverrides\": 1}"] {
        home.write("project/.claude/settings.local.json", broken);
        assert_eq!(start(&[]), only_tools, "{broken}");
    }
    home.write("project/.claude/settings.local.json", "{\"skillOverrides\": {\"zz-four\": \"off\"}}");
    assert_eq!(start(&[]), only_tools, "no skill is left");
}

#[test]
fn a_claude_that_starts_this_program_is_not_started() {
    let home = starting();
    home.command("claude", &format!("exec {NAME} claude \"$@\""));
    let done = home.ask(&["claude", "-p", "x"]);
    assert_eq!(done.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&done.stderr).contains("An alias does not do that"));
}

#[test]
fn a_start_that_does_more_than_leaving_tools_out_is_refused() {
    let home = Home::new();
    for more in [
        "",
        "keeps = [\"Bash\"]",
        "skills_by_name = [\"loop\"]",
        "without = [\"Bash(git *)\"]",
        "without = [\"\"]",
        "without = [\"A\"]\nenv = { B = \"c\" }",
    ] {
        let unit = format!(
            "unit = \"lean\"\nversion = \"1\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\n\
             [[function]]\nname = \"f\"\nwhat = \"invented\"\ncategory = \"Code\"\nway = \"start\"\n{more}\n"
        );
        let said = home.refused(&["unit", "add", text(&home.write("units/lean.toml", unit))]);
        assert!(said.contains("names the built-in tools that it leaves out"), "{more}: {said}");
    }
}

#[test]
fn every_way_has_a_name_that_a_stranger_understands() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let today: Value = serde_json::from_slice(&std::fs::read(folder.join("tables/today.json")).unwrap()).unwrap();
    let entries = today["states"].as_array().unwrap().iter().flat_map(|state| state["entries"].as_array().unwrap());
    let mut names: Vec<&str> = entries
        .map(|entry| {
            assert_ne!(entry["name"], entry["id"], "it needs a line `title` in its unit");
            entry["name"].as_str().unwrap()
        })
        .collect();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "two ways have the same name");
}

#[test]
fn claude_starts_in_one_way_only() {
    let home = Home::new();
    let place = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("units/claude-short.toml");
    home.command("claude", "printf '%s|' \"$@\"");
    home.say(&["unit", "add", text(&place)]);
    let [few, four] = ["claude-short.gentle", "claude-short.four-tools"];
    let few_tools = "--disallowedTools=Workflow,ScheduleWakeup,ReportFindings,ListAgents|";
    assert_eq!(home.say(&["claude", "-p"]), "-p|");
    home.say(&["switch", few, "on"]);
    assert!(home.say(&["claude"]).ends_with(few_tools));
    assert!(home.say(&["switch", four, "on"]).contains(&format!("{few} is off now")));
    assert_eq!(home.say(&["claude", "-p"]), "--tools=Bash,Edit,Read,Write|-p|");
    assert!(home.say(&["switch", few, "on"]).contains(&format!("{four} is off now")));
    assert!(home.say(&["claude"]).ends_with(few_tools));
}

#[test]
fn a_start_that_gives_something_up_asks_first_even_when_it_won() {
    let home = Home::new();
    let place = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("units/claude-short.toml");
    home.command("claude", "printf '%s|' \"$@\"");
    let unit = std::fs::read_to_string(place).unwrap();
    let [few, four] = ["claude without four tools, its own skills by name only", "claude --tools=Bash,Edit,Read,Write"];
    home.write("units/claude-short.toml", &unit);
    home.say(&["unit", "add", text(&home.path("units/claude-short.toml"))]);
    let won = |side: &str, plain: &str| {
        let mut one = winning(side, "-", side, -9.0);
        for (field, value) in [
            ("test", "small-start"),
            ("plain", plain),
            ("metric", "cost in dollars"),
            ("state", "on"),
            ("reason", "proven"),
        ] {
            one[field] = value.into();
        }
        one
    };
    let source = json!({"schema": "ai-tool-bench-best/1", "version": "one", "kind": "invented", "from": "a test",
        "choices": [], "plain": [won("gentle", few), won("four-tools", four)]});
    let source = home.write("best.json", source.to_string());
    let said = home.say(&["table", "make", text(&source), "--units", text(&home.path("units"))]);
    home.say(&["table", "use", text(&home.write("one.tsv", said)), "--invented"]);
    assert!(home.say(&["claude"]).contains("--disallowedTools="), "{}", home.say(&["list"]));
    let waiting = home.say(&["waiting"]);
    assert!(waiting.contains("helpers, skills, web pages"), "{waiting}");
    assert!(home.refused(&["switch", "claude-short.four-tools", "on"]).contains("needs your yes in words"));
    let loss = unit.lines().find_map(|line| line.strip_prefix("loss = \"")).unwrap().trim_end_matches('"');
    let said = home.say(&["accept", &format!("claude-short.four-tools: {loss}")]);
    assert!(said.contains("claude-short.gentle is off now"), "{said}");
    assert_eq!(home.say(&["claude"]), "--tools=Bash,Edit,Read,Write|");
}

#[test]
fn a_test_of_reading_gives_a_reason_and_never_switches_on() {
    let home = Home::new();
    let unit = std::fs::read_to_string(unit_of("lists.toml")).unwrap();
    let hash = unit.lines().find_map(|line| line.strip_prefix("hash = \"")).unwrap().trim_end_matches('"');
    home.write("units/lists.toml", &unit);
    let best = json!({"schema": "ai-tool-bench-best/1", "version": "one", "kind": "invented", "from": "a test", "choices": []});
    let best = home.write("bench/results/best.json", best.to_string());
    let row = |hash: &str, as_well: bool| {
        let one = json!({"command": "ls", "way": "lists.ls", "program_sha256": hash, "projects": 20, "of": 60,
            "right_plain": 60, "right_short": 58, "reads_as_well": as_well});
        let file = json!({"test": "short-outputs-again", "commands": [one]});
        home.write("bench/sessions/short-outputs-again-result/result.json", file.to_string());
        let table = home.say(&["table", "make", text(&best), "--units", text(&home.path("units"))]);
        table.lines().find(|line| line.starts_with("switch\tlists.ls\t")).unwrap().to_string()
    };
    let good = row(hash, true);
    assert!(
        good.contains("\toff\tshort-outputs-again\t20\tread-as-well\tClaude reads it as well, so you may"),
        "{good}"
    );
    assert!(good.contains("`ls` 58 of 60, and 60 from the plain output"), "{good}");
    assert!(row(hash, false).contains("\toff\tshort-outputs-again\t20\tread-worse\t"));
    assert!(row(&"0".repeat(64), true).contains("\toff\t-\t0\tno-test\t"));
}

#[test]
fn a_unit_names_the_test_of_reading_that_it_was_asked_in() {
    let home = Home::new();
    let hash = |name: &str| {
        let unit = std::fs::read_to_string(unit_of(&format!("{name}.toml"))).unwrap();
        home.write(&format!("units/{name}.toml"), &unit);
        unit.lines().find_map(|line| line.strip_prefix("hash = \"")).unwrap().trim_end_matches('"').to_string()
    };
    let (lists, blame, joined) = (hash("lists"), hash("blame"), hash("joined"));
    let best = json!({"schema": "ai-tool-bench-best/1", "version": "one", "kind": "invented", "from": "a test", "choices": []});
    let best = home.write("bench/results/best.json", best.to_string());
    for (test, command, way, program, projects) in [
        ("short-outputs", "git blame", "blame.lines", &blame, 20),
        ("short-outputs-again", "find", "lists.find", &lists, 34),
        ("new-forms", "several commands", "joined.lines", &joined, 33),
    ] {
        let one = json!({"command": command, "way": way, "program_sha256": program, "projects": projects, "of": 60,
            "right_plain": 60, "right_short": 60, "reads_as_well": true});
        let file = json!({"test": test, "commands": [one]});
        home.write(&format!("bench/sessions/{test}-result/result.json"), file.to_string());
    }
    let table = home.say(&["table", "make", text(&best), "--units", text(&home.path("units"))]);
    assert!(table.contains("\toff\tshort-outputs\t20\tread-as-well\t"), "{table}");
    assert!(table.contains("\toff\tshort-outputs-again\t34\tread-as-well\t"), "{table}");
    assert!(table.contains("\toff\tnew-forms\t33\tread-as-well\t"), "{table}");
}

#[test]
fn a_way_of_our_own_that_is_left_to_a_person_asks_first() {
    let home = Home::new();
    home.write("units/claude-short.toml", std::fs::read_to_string(unit_of("claude-short.toml")).unwrap());
    let made = |waits: &str, change: f64| {
        let mut one = winning("four-tools", "-", "claude --tools=Bash,Edit,Read,Write", change);
        for (field, value) in [("test", "small-start"), ("reason", "ours-waits"), ("waits", waits)] {
            one[field] = value.into();
        }
        let source = json!({"schema": "ai-tool-bench-best/1", "version": "one", "kind": "invented", "from": "a test",
            "choices": [], "plain": [one]});
        let source = home.write("best.json", source.to_string());
        home.say(&["table", "make", text(&source), "--units", text(&home.path("units"))])
    };
    let asks = made("person", -9.0);
    assert!(asks.contains("\tnamed-loss\tYour choice, because helpers, skills"), "{asks}");
    assert!(asks.contains("\nloss\tclaude-short.four-tools\t") && !asks.contains("\ton\t"), "{asks}");
    for other in [made("second recording", -9.0), made("person", 9.0)] {
        assert!(other.contains("\tours-waits\t") && !other.contains("\nloss\t"), "{other}");
    }
}

#[test]
fn a_sentence_reaches_claude_only_after_a_yes_and_at_the_end_of_a_request() {
    let home = Home::new();
    let ask = |prompt: &str| home.hook("prompt", &json!({"session_id": "one", "prompt": prompt}).to_string());
    let marked = "Add the feature. +attacker";
    assert_eq!(ask(marked), "", "off until a person says yes");
    let said = home.refused(&["accept", "attacker: a typical job costs 1% more"]);
    assert!(said.contains("accept 'attacker: a typical job costs 73.5% more'"), "{said}");
    assert_eq!(ask(marked), "");
    home.say(&["accept", "attacker: a typical job costs 73.5% more"]);
    let answer: Value = serde_json::from_str(&ask("Add the feature. +attacker\n")).unwrap();
    let want = json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit",
        "additionalContext": "Think like an attacker, and close every hole that you find."}});
    assert_eq!(answer, want);
    let words = answer["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    assert!(words.len() <= 59, "{} letters", words.len());
    for plain in ["Add the feature.", "+attacker is a word here", "Add it.+attacker", "Add it. +review", ""] {
        assert_eq!(ask(plain), "", "{plain}");
    }
    home.say(&["off"]);
    assert_eq!(ask(marked), "");
    home.say(&["on"]);
    assert_ne!(ask(marked), "");
    home.say(&["accept", "--not", "attacker"]);
    assert_eq!(ask(marked), "");
}

#[test]
fn a_sentence_alone_is_enough_for_the_setup() {
    let home = Home::new();
    home.say(&["accept", "attacker: a typical job costs 73.5% more"]);
    home.say(&["setup", "--yes"]);
    let text = std::fs::read_to_string(home.path("home/.claude/settings.json")).unwrap();
    let settings: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(settings["hooks"]["UserPromptSubmit"][0]["hooks"][0]["args"], json!(["hook", "prompt"]));
    home.say(&["removal", "--yes"]);
    assert!(!home.path("home/.claude/settings.json").exists());
}

#[test]
fn the_prompt_hook_is_there_only_while_a_sentence_is_on() {
    let home = ready();
    let place = home.path("home/.claude/settings.json");
    let old = "{ \"model\": \"x\" }";
    std::fs::write(&place, old).unwrap();
    let now = || std::fs::read_to_string(&place).unwrap();
    home.say(&["switch", "alpha.f", "on"]);
    home.say(&["setup", "--yes"]);
    let without = now();
    assert!(!without.contains("UserPromptSubmit"), "{without}");

    let said = home.say(&["accept", "attacker: a typical job costs 73.5% more"]);
    assert!(said.contains("+     \"UserPromptSubmit\""), "{said}");
    let with: Value = serde_json::from_str(&now()).unwrap();
    assert_eq!(with["hooks"]["UserPromptSubmit"][0]["hooks"][0]["args"], json!(["hook", "prompt"]));
    home.say(&["off"]);
    home.say(&["on"]);
    home.say(&["accept", "--not", "attacker"]);
    assert_eq!(now(), without);
    home.say(&["accept", "attacker: a typical job costs 73.5% more"]);
    home.say(&["removal", "--yes"]);
    assert_eq!(now(), old);
}

#[test]
fn what_a_test_found_against_a_way_stands_in_the_table_and_in_the_readme() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = std::fs::read_to_string(folder.join("tables/today.tsv")).unwrap();
    let why = |id: &str| table.lines().find(|line| line.starts_with(&format!("switch\t{id}\t"))).unwrap();
    let unit = std::fs::read_to_string(unit_of("flavors.toml")).unwrap();
    let weakness = unit.split("weakness = \"").nth(1).unwrap().split('"').next().unwrap();
    assert!(why("flavors.json").contains(weakness), "{}", why("flavors.json"));
    assert!(std::fs::read_to_string(folder.join("README.md")).unwrap().contains(weakness));
    assert!(why("jq.pasted-json").contains("It stays on by that test of its own. flavors.json did better"));
}

#[test]
fn a_removal_without_a_setup_leaves_the_settings_as_they_are() {
    let home = Home::new();
    let settings = home.write("home/.claude/settings.json", "{\"model\":\"x\"}\n");
    home.say(&["removal", "--yes"]);
    assert_eq!(std::fs::read_to_string(settings).unwrap(), "{\"model\":\"x\"}\n");
}

#[test]
fn a_pasted_page_has_an_offer_from_each_of_the_two_ways_and_neither_is_on() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = std::fs::read_to_string(folder.join("tables/today.tsv")).unwrap();
    for way in ["page.pasted-page", "html-to-markdown.pasted-page"] {
        let line = |kind: &str| table.lines().find(|l| l.starts_with(&format!("{kind}\t{way}\t")));
        assert!(line("switch").is_some_and(|l| l.contains("\toff\t") && l.contains("\tnamed-loss\t")), "{way}");
        assert!(line("loss").is_some_and(|l| l.contains(" are missing")), "{way}");
    }
}
