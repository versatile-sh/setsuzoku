//! Tables, switches, sessions, and the setup of Claude Code.

mod common;

use common::{Home, PROGRAM, Tool, text};
use serde_json::{Value, json};
use std::process::Command;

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

fn before(home: &Home, session: &str, command: &str) -> Option<Value> {
    let input = json!({"session_id": session, "cwd": text(&home.path("work")), "tool_name": "Bash", "permission_mode": "bypassPermissions",
        "tool_input": {"command": command, "description": "d", "timeout": 5000}});
    let answer = home.hook("before", &input.to_string());
    (!answer.is_empty()).then(|| serde_json::from_str(&answer).unwrap())
}

fn rewritten(home: &Home, session: &str, command: &str) -> Option<String> {
    let answer = before(home, session, command)?;
    Some(answer["hookSpecificOutput"]["updatedInput"]["command"].as_str().unwrap().to_string())
}

fn start(home: &Home, session: &str) -> String {
    home.hook("start", &json!({"session_id": session, "hook_event_name": "SessionStart"}).to_string())
}

fn shell(home: &Home, line: &str) -> String {
    String::from_utf8(home.start("sh").args(["-c", line]).output().unwrap().stdout).unwrap()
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
    assert!(home.say(&["list"]).contains("`ai-tool-select renew` looks again"));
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

    let line = rewritten(&home, "first", "show -s x").unwrap();
    assert!(line.starts_with(PROGRAM) && line.ends_with(" -- show -s x"), "{line}");
    assert_eq!(shell(&home, &line), "alpha\n");
    assert_eq!(rewritten(&home, "first", "read-it"), None);
    assert_eq!(rewritten(&home, "second", "show"), None);
    assert_eq!(shell(&home, &rewritten(&home, "second", "read-it").unwrap()), "beta\n");
    assert_eq!(rewritten(&home, "never-started", "read-it"), None);

    home.say(&["off"]);
    assert_eq!(rewritten(&home, "first", "show"), None);
    assert_eq!(shell(&home, &line), "original\n", "off counts at once, even for a line that is already on its way");
    home.say(&["on"]);
    assert!(rewritten(&home, "first", "show").is_some());
}

#[test]
fn the_hook_changes_the_command_and_nothing_else() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    let answer = before(&home, "s", "show 'a b'").unwrap();
    let inside = &answer["hookSpecificOutput"];
    assert_eq!(inside.as_object().unwrap().len(), 2, "no decision about permission: {answer}");
    assert_eq!(inside["updatedInput"]["description"], "d");
    assert_eq!(inside["updatedInput"]["timeout"], 5000);
    for command in
        ["show | cat", "show > x", "show; rm x", "A=1 show", "show $X", "show *", "shown", "show -t", "sudo show", ""]
    {
        assert_eq!(before(&home, "s", command), None, "{command}");
    }
    for input in ["", "{", "[]", "{}", r#"{"session_id":"s","tool_name":"Read","tool_input":{"command":"show"}}"#] {
        assert_eq!(home.hook("before", input), "", "{input}");
        assert_eq!(home.hook("start", input), "", "{input}");
    }
}

#[test]
fn a_rule_of_the_user_about_a_program_keeps_the_wrapper_away() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    let with = |file: &str, kind: &str, rule: &str| {
        home.write(file, json!({"permissions": {kind: [rule]}}).to_string());
        let found = before(&home, "s", "show").is_some();
        std::fs::remove_file(home.path(file)).unwrap();
        found
    };
    for file in ["home/.claude/settings.json", "work/.claude/settings.json", "work/.claude/settings.local.json"] {
        for rule in ["Bash(show:*)", "Bash(show)", "Bash(show -x)", "Bash", "Bash(*)", "Bash(sho*)", "*"] {
            assert!(!with(file, "deny", rule) && !with(file, "ask", rule), "{file} {rule}");
        }
        assert!(
            with(file, "deny", "Bash(rm:*)") && with(file, "deny", "Read(x)") && with(file, "allow", "Bash(show:*)")
        );
    }
    home.write("home/.claude/settings.json", "{ broken");
    assert_eq!(before(&home, "s", "show"), None);
}

#[test]
fn the_hook_never_causes_a_new_question() {
    let home = ready();
    home.say(&["switch", "alpha.f", "on"]);
    start(&home, "s");
    let ask = |mode: &str| {
        let input = json!({"session_id": "s", "cwd": text(&home.path("work")), "tool_name": "Bash", "permission_mode": mode,
            "tool_input": {"command": "show"}});
        !home.hook("before", &input.to_string()).is_empty()
    };
    let started = |flag: &str| {
        let input = json!({"session_id": "s", "tool_name": "Bash", "permission_mode": "bypassPermissions", "tool_input": {"command": "show"}});
        let line = "printf %s \"$2\" | { \"$1\" hook before; true; }";
        !home
            .start("sh")
            .args(["-c", line, "sh", PROGRAM, &input.to_string(), flag])
            .output()
            .unwrap()
            .stdout
            .is_empty()
    };
    assert!(started("--verbose") && !started("--disallowedTools") && !started("--settings=x"));
    let modes = ["default", "acceptEdits", "plan", "auto", "dontAsk", ""];
    assert!(ask("bypassPermissions") && !modes.iter().any(|m| ask(m)));
    home.write("home/.claude/settings.json", json!({"permissions": {"allow": ["Bash(show:*)", "Read"]}}).to_string());
    assert!(!modes.iter().any(|m| ask(m)), "the user allowed one program, not the wrapper");
    home.write("home/.claude/settings.json", json!({"permissions": {"allow": ["Bash"]}}).to_string());
    assert!(modes.iter().all(|m| ask(m)));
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
    assert_eq!(settings["hooks"]["PreToolUse"][0]["hooks"][0]["args"], json!(["hook", "before"]));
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
    settings["hooks"]["PreToolUse"]
        .as_array_mut()
        .unwrap()
        .push(json!({"matcher": "Bash", "hooks": [{"type": "command", "command": "rtk"}]}));
    std::fs::write(&place, settings.to_string()).unwrap();
    assert!(home.say(&["setup", "--anyway"]).contains("another hook looks at Bash commands too"));
    home.say(&["removal", "--yes"]);
    let left: Value = serde_json::from_slice(&std::fs::read(&place).unwrap()).unwrap();
    let want = json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "rtk"}]}]}, "model": "new"});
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
    for odd in ["[]", "{\"hooks\": 1}", "{ broken", "{\"hooks\": {\"PreToolUse\": {}}}"] {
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

fn in_session(home: &Home, session: &str) -> String {
    rewritten(home, session, "show").map_or_else(|| "original\n".into(), |line| shell(home, &line))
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

    let seen = ["one", "two", "three"].map(|s| in_session(home, s));
    assert_eq!(seen, ["original\n", "alpha\n", "original\n"], "each session keeps what it started with");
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

#[test]
fn the_table_of_today_switches_nothing_on() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = std::fs::read_to_string(folder.join("tables/2026-12-24.tsv")).unwrap();
    assert!(table.contains("\nkind\tmeasured\n"));
    let switches: Vec<Vec<&str>> =
        table.lines().filter(|l| l.starts_with("switch")).map(|l| l.split('\t').collect()).collect();
    assert!(switches.len() > 20 && switches.iter().all(|s| s[4] == "off"));
    let described =
        std::fs::read_dir(folder.join("units")).unwrap().flatten().map(|f| std::fs::read_to_string(f.path()).unwrap());
    assert_eq!(described.map(|t| t.matches("[[function]]").count()).sum::<usize>(), switches.len());
    assert!(Command::new(PROGRAM).arg("--version").output().unwrap().status.success());
}
