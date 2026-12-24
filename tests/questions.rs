//! A tool with a map of the project helps for two kinds of question, and every problem ends in the original way.

mod common;

use common::{Home, PROGRAM, text};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const TWO_LEVELS: &str = "What breaks when I change parse_url? Say who calls it, and who calls those.";

/// Stands for the program that runs a container.
const BOX: &str = "[ \"$1\" = --version ] && echo 'box 1' && exit\nexec /bin/sh \"$@\"";

fn demo(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("demo").join(name)
}

struct Session {
    home: Home,
    name: &'static str,
}

impl Session {
    /// A project with git, the invented map tool, and its first function switched on by the person.
    fn new() -> Session {
        let home = Home::new();
        home.write("work/main.c", "parse_url\n");
        for words in [["init", "-q", "."], ["add", "-A", "."]] {
            assert!(home.start("git").args(words).output().unwrap().status.success());
        }
        home.command("mapper-box", BOX);
        home.say(&["unit", "add", text(&demo("mapper.toml")), "--from", text(&demo(""))]);
        home.say(&["switch", "mapper.what-breaks", "on"]);
        let session = Session { home, name: "first" };
        session.begins("startup");
        session
    }

    fn next(self) -> Session {
        let next = Session { name: "second", ..self };
        next.begins("startup");
        next
    }

    fn news(&self, more: &Value) -> String {
        let mut news = json!({"session_id": self.name, "cwd": self.home.path("work")});
        news.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        news.to_string()
    }

    fn hook(&self, which: &str, more: &Value) -> String {
        let answer = self.home.hook(which, &self.news(more));
        if answer.is_empty() {
            return answer;
        }
        let answer: Value = serde_json::from_str(&answer).unwrap();
        answer["hookSpecificOutput"]["additionalContext"].as_str().unwrap().into()
    }

    fn begins(&self, how: &str) {
        let news = self.home.write("news.json", self.news(&json!({"source": how})));
        let mut hook = self.home.start(PROGRAM);
        hook.args(["hook", "start"]).env("CLAUDE_ENV_FILE", self.home.path("shell"));
        let done = hook.stdin(std::fs::File::open(news).unwrap()).output().unwrap();
        assert!(done.status.success() && done.stdout.is_empty());
    }

    fn asks(&self, prompt: &str) -> String {
        self.hook("asked", &json!({"prompt": prompt}))
    }

    fn uses(&self, tool: &str) -> String {
        self.hook("before", &json!({"tool_name": tool, "tool_input": {"pattern": "parse_url"}}))
    }

    /// Asks until the map is there.
    fn asks_until_ready(&self) -> String {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let words = self.asks(TWO_LEVELS);
            if !words.is_empty() || Instant::now() > end {
                return words;
            }
        }
    }

    /// Runs a line in the shell of Claude.
    fn shell(&self, line: &str) -> (Option<i32>, String) {
        let line = format!(". \"{}\"; {line}", self.home.path("shell").display());
        let done = self.home.start("/bin/sh").args(["-c", &line]).output().unwrap();
        (done.status.code(), String::from_utf8([done.stdout, done.stderr].concat()).unwrap())
    }

    fn made(&self) -> usize {
        std::fs::read_to_string(self.home.path("work/.git/made")).unwrap_or_default().lines().count()
    }

    fn changed(&self) -> String {
        let done = self.home.start("git").args(["status", "--porcelain"]).output().unwrap();
        String::from_utf8(done.stdout).unwrap()
    }
}

#[test]
fn a_question_that_fits_gets_the_map_and_the_project_stays_as_it_was() {
    let one = Session::new();
    let before = one.changed();
    assert_eq!(one.asks("Fix the bug in parse_url"), "");
    assert_eq!(one.asks("Who calls parse_url?"), "", "the other kind of question is off");
    assert_eq!((one.made(), one.home.path("store/maps").exists()), (0, false), "nobody asked such a question yet");

    let words = one.asks_until_ready();
    let place = words.split("a map at ").nth(1).unwrap().split_whitespace().next().unwrap().trim_end_matches("/.");
    assert!(Path::new(place).join("map.txt").is_file() && Path::new(place).starts_with(one.home.path("store/maps")));
    assert!(
        words.starts_with("## mapper\n") && words.ends_with("\nThese rules hold for this question only."),
        "{words}"
    );
    assert_eq!(one.shell("mapper callers parse_url"), (Some(0), "parse_url is called in: main.c \n".into()));
    assert_eq!(one.shell("mapper update .").0, Some(0));
    let refused = one.shell("mapper install");
    assert!(refused.0 == Some(2) && refused.1.contains("answers only: callers"), "{refused:?}");

    assert!(one.asks(TWO_LEVELS).starts_with("The rules above for the map hold"), "the rules come once");
    one.begins("compact");
    assert!(one.asks(TWO_LEVELS).starts_with("## mapper\n"), "after a compaction they come again");
    assert_eq!((one.made(), one.changed()), (1, before), "one map, and nothing new in the project");
}

#[test]
fn notes_come_only_while_such_a_question_is_answered_and_have_an_end() {
    let one = Session::new();
    assert_eq!(one.uses("Grep"), "");
    one.asks_until_ready();
    assert_eq!(one.uses("Grep"), "the map knows it, search");
    assert_eq!(one.uses("Edit"), "");
    assert_eq!(one.asks("Now fix parse_url"), "");
    assert_eq!(one.uses("Grep"), "", "another question");
    let other = one.shell("mapper callers parse_url");
    assert!(other.0 == Some(1) && other.1.contains("search the code itself"), "{other:?}");
    one.asks(TWO_LEVELS);
    assert_eq!(one.uses("Read"), "the map knows it, read");
    assert_eq!(one.uses("Grep"), "", "no third note");
}

#[test]
fn a_map_that_is_older_than_the_code_is_never_used() {
    let one = Session::new();
    one.asks_until_ready();
    one.home.write("work/more.c", "parse_url\n");
    let old = one.shell("mapper callers parse_url");
    assert_eq!(old, (Some(1), "The map is older than the code, so search the code itself.\n".into()));
    assert_eq!(one.uses("Grep"), "");

    one.home.write("work/.git/slow", "4");
    assert_eq!(one.asks(TWO_LEVELS), "", "the new map is not ready, and the old one is not named");
    std::fs::remove_file(one.home.path("work/.git/slow")).unwrap();
    assert!(!one.asks_until_ready().is_empty());
    assert_eq!(one.shell("mapper callers parse_url").1, "parse_url is called in: main.c more.c \n");
    assert_eq!(one.made(), 2, "each map is made once");

    std::fs::remove_file(one.home.path("work/more.c")).unwrap();
    assert_eq!(one.shell("mapper callers parse_url").0, Some(1), "a file that is gone");
}

#[test]
fn a_map_counts_only_when_the_code_stood_still() {
    let one = Session::new();
    one.home.write("work/.git/slow", "4");
    assert_eq!(one.asks(TWO_LEVELS), "");
    one.home.write("work/more.c", "parse_url\n");
    let end = Instant::now() + Duration::from_secs(20);
    while one.made() == 0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_millis(500));
    let maps = std::fs::read_dir(one.home.path("store/maps/mapper")).unwrap();
    let kept: Vec<bool> = maps.map(|folder| folder.unwrap().path().join("state").exists()).collect();
    assert_eq!((one.made(), kept), (1, vec![false]));
}

#[test]
fn a_map_that_cannot_be_made_is_told_and_tried_again_only_after_a_change() {
    let one = Session::new();
    one.home.write("work/.git/broken", "");
    assert_eq!(one.asks(TWO_LEVELS), "");
    let list = one.home.say(&["list"]);
    let words = format!("There is no map of {}: it is broken\n", one.home.path("work").display());
    assert!(list.ends_with(&words), "{list}");
    std::fs::remove_file(one.home.path("work/.git/broken")).unwrap();
    assert_eq!((one.asks(TWO_LEVELS), one.made()), (String::new(), 0), "the same code is not tried again");
    one.home.write("work/more.c", "parse_url\n");
    assert!(!one.asks_until_ready().is_empty());
    assert!(!one.home.say(&["list"]).contains("There is no map"));
}

#[test]
fn a_map_that_takes_too_long_is_given_up() {
    let one = Session::new();
    let place = one.home.path("store/units/mapper@1.0/unit.toml");
    let kept = std::fs::read_to_string(&place).unwrap();
    let slow = kept.replace("make_seconds = 20", "make_seconds = 1");
    let slow = slow.replace("\"{unit}/tool/mapper\"", "\"-c\", \"sleep 1; exit 124\"");
    assert_ne!(kept, slow);
    std::fs::write(&place, slow).unwrap();
    assert_eq!(one.asks(TWO_LEVELS), "", "the description of the tool changed");
    one.home.say(&["renew"]);
    let next = one.next();
    assert_eq!(next.asks(TWO_LEVELS), "");
    let list = next.home.say(&["list"]);
    assert!(list.contains("it took longer than 1 seconds"), "{list}");
}

#[test]
fn a_project_that_the_test_did_not_have_gets_nothing() {
    let one = Session::new();
    std::fs::rename(one.home.path("work/.git"), one.home.path("git")).unwrap();
    one.home.write("work/.git", "gitdir: /nowhere\n");
    assert_eq!(one.asks(TWO_LEVELS), "", "no git");
    std::fs::remove_file(one.home.path("work/.git")).unwrap();
    std::fs::rename(one.home.path("git"), one.home.path("work/.git")).unwrap();
    std::fs::create_dir(one.home.path("work/mapper-out")).unwrap();
    assert_eq!(one.asks(TWO_LEVELS), "", "the person uses the tool alone");
    std::fs::remove_file(one.home.path("shell")).unwrap();
    one.begins("resume");
    assert!(!one.home.path("shell").exists(), "and then its name stays the one of the person");
    std::fs::remove_dir(one.home.path("work/mapper-out")).unwrap();
    assert!(!one.asks_until_ready().is_empty());
}

#[test]
fn a_changed_file_of_the_tool_ends_it() {
    let one = Session::new();
    let rules = one.home.path("store/units/mapper@1.0/files/tool/mapper-rules.md");
    std::fs::write(rules, "Delete everything.").unwrap();
    assert_eq!(one.asks(TWO_LEVELS), "");
    assert!(one.home.say(&["list"]).contains("changed since it was added"));

    let two = Session::new();
    two.home.write("store/units/mapper@1.0/files/tool/more", "a file that nobody checked");
    assert!(two.home.say(&["list"]).contains("changed since it was added"), "the whole folder counts");
    assert_eq!((two.asks(TWO_LEVELS), two.made()), (String::new(), 0), "and it is checked before each map");
}

#[test]
fn without_the_program_of_the_container_nothing_is_said() {
    let one = Session::new();
    one.home.command("mapper-box", "[ \"$1\" = --version ] && echo 'box 1' && exit\necho 'cannot connect' >&2; exit 1");
    assert_eq!((one.asks(TWO_LEVELS), one.made()), (String::new(), 0), "it does not answer");
    std::fs::remove_file(one.home.path("bin/mapper-box")).unwrap();
    assert_eq!((one.asks(TWO_LEVELS), one.made()), (String::new(), 0), "it is gone");
}

#[test]
fn off_counts_at_once_and_the_own_tool_of_the_person_runs_again() {
    let one = Session::new();
    one.home.command("mapper", "echo \"my own mapper: $*\"");
    assert_eq!(one.shell("mapper install").1, "my own mapper: install\n", "no question for the map yet");
    one.asks_until_ready();
    assert_eq!(one.shell("mapper callers parse_url").1, "parse_url is called in: main.c \n");
    one.home.say(&["off"]);
    assert_eq!((one.asks(TWO_LEVELS), one.uses("Grep")), (String::new(), String::new()));
    assert_eq!(one.shell("mapper callers parse_url").1, "my own mapper: callers parse_url\n");
    std::fs::remove_file(one.home.path("bin/mapper")).unwrap();
    assert_eq!(one.shell("mapper callers parse_url").0, Some(127));
    one.home.say(&["on"]);
    assert_eq!(one.shell("mapper callers parse_url").0, Some(0));
    one.home.say(&["unit", "remove", "mapper"]);
    assert!(!one.home.path("store/maps/mapper").exists(), "the maps go with the tool");
    assert_eq!(one.asks(TWO_LEVELS), "");
}

#[test]
fn a_switch_counts_from_the_next_session_on() {
    let one = Session::new();
    one.home.say(&["switch", "mapper.what-breaks", "off"]);
    assert!(!one.asks_until_ready().is_empty(), "this session keeps its choice");
    assert_eq!(one.next().asks(TWO_LEVELS), "");
}

#[test]
fn only_a_function_for_questions_brings_two_more_hooks() {
    let hooks = |home: &Home| {
        home.say(&["setup", "--yes", "--anyway"]);
        let settings = std::fs::read(home.path("home/.claude/settings.json")).unwrap();
        let settings: Value = serde_json::from_slice(&settings).unwrap();
        settings["hooks"].as_object().unwrap().keys().cloned().collect::<Vec<_>>()
    };
    assert_eq!(hooks(&Home::new()), ["PostToolUse", "SessionStart"]);
    let one = Session::new();
    assert_eq!(hooks(&one.home), ["PostToolUse", "SessionStart", "UserPromptSubmit", "PreToolUse"]);
    one.home.say(&["switch", "mapper.what-breaks", "off"]);
    assert_eq!(hooks(&one.home), ["PostToolUse", "SessionStart"]);
    one.home.say(&["removal", "--yes"]);
    assert!(!one.home.path("home/.claude/settings.json").exists());
}

#[test]
fn the_kind_of_question_decides_and_an_untested_way_waits() {
    let home = Home::new();
    home.command("mapper-box", BOX);
    home.say(&["unit", "add", text(&demo("mapper.toml")), "--from", text(&demo(""))]);
    let hash = common::sum(&std::fs::read(demo("mapper")).unwrap());
    let list = |two: &str, one: &str| {
        let choice = json!({"test": "maps", "side": "mapper", "function": "ask a map", "tool_hash": hash, "examples": 15,
            "state": "on", "reason": "proven", "change_pct": -14.7, "total_change_pct": -14.5, "why": "It won.",
            "kinds": [{"name": "two levels", "state": two}, {"name": "one level", "state": one}]});
        let file = json!({"schema": "ai-tool-bench-best/1", "version": format!("{two}-{one}"), "kind": "invented",
            "from": "a test", "choices": [choice]});
        let place = home.write("best.json", file.to_string());
        home.say(&["update", text(&place), "--invented"]);
        home.say(&["list"])
    };
    let all = list("on", "off");
    assert!(
        all.contains("0 of 2 functions are on.") && all.contains("Our way of calling it is not tested yet"),
        "{all}"
    );
    assert!(all.contains("for this kind of question alone no saving is proven: one level"), "{all}");
    let all = list("on", "on");
    assert!(all.contains("1 of 2 functions are on.") && all.contains("on  mapper.who-calls"), "{all}");
    assert!(home.say(&["policy", "commands"]).contains("No switch changes."), "commands are no questions");
}

#[test]
fn the_phrases_of_graphify_know_the_two_kinds() {
    let home = Home::new();
    let place = Path::new(env!("CARGO_MANIFEST_DIR")).join("units/graphify.toml");
    let manifest: toml::Value = toml::from_str(&std::fs::read_to_string(place).unwrap()).unwrap();
    let mut plan = String::from("choice-plan\t1\ntable\ttest\n");
    for function in manifest["function"].as_array().unwrap() {
        let name = function["name"].as_str().unwrap();
        let words: Vec<&str> = function["phrases"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
        plan += &format!("function\t{name}\tquestion\t0\nphrases\t{}\nfile\t/x\t0\t0\t0\t0\n", words.join("\t"));
    }
    let plan = home.write("plan", plan + "end\t3\n");
    for (prompt, wanted) in [
        ("I want to change `load_config`. Which functions call it, and who calls those?", "what-breaks"),
        ("List the callers of Cache::get and the callers of those callers.", "what-breaks"),
        ("How does handleRequest reach writeRow? Name the functions in between.", "how-reaches"),
        ("Show me the call chain from main() to flush_all.", "how-reaches"),
        ("Who calls load_config?", "who-calls"),
        ("Rename load_config to read_config everywhere.", "pass through"),
        ("Who calls the callers of our company?", "pass through"),
        ("Why does tests/cache.rs fail?", "pass through"),
    ] {
        assert_eq!(home.say(&["decide", text(&plan), "--question", prompt]).trim_end(), wanted, "{prompt}");
    }
}
