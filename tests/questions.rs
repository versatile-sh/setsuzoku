//! A tool with a map of the project: Claude hears when to ask it, and every problem ends in the original way.

mod common;

use common::{Home, PROGRAM, text};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const WORDS: &str = "This code has a map. Ask it only for two levels (`mapper callers NAME`).";
const ASK: &str = "mapper callers parse_url";
const LATE: &str = "The map is not ready yet, so search the code itself.\n";
const NONE: &str = "There is no map of this code, so search the code itself.\n";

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
        Session { home, name: "first" }
    }

    /// A project whose first session began and heard of the map.
    fn told() -> Session {
        let one = Session::new();
        assert_eq!(one.begins(), WORDS);
        one
    }

    fn next(self) -> Session {
        Session { name: "second", ..self }
    }

    /// What Claude hears at the start of the session.
    fn begins(&self) -> String {
        let news = json!({"session_id": self.name, "cwd": self.home.path("work"), "source": "startup"});
        let news = self.home.write("news.json", news.to_string());
        let mut hook = self.home.start(PROGRAM);
        hook.args(["hook", "start"]).env("CLAUDE_ENV_FILE", self.home.path("shell"));
        let done = hook.stdin(std::fs::File::open(news).unwrap()).output().unwrap();
        assert!(done.status.success());
        String::from_utf8(done.stdout).unwrap()
    }

    /// Runs a line in the shell of Claude.
    fn shell(&self, line: &str) -> (Option<i32>, String) {
        let line = format!("[ ! -f \"$1\" ] || . \"$1\"; {line}");
        let place = self.home.path("shell");
        let done = self.home.start("/bin/sh").args(["-c", &line, "sh"]).arg(place).output().unwrap();
        (done.status.code(), String::from_utf8([done.stdout, done.stderr].concat()).unwrap())
    }

    /// Asks the map until it is there.
    fn asks(&self) -> String {
        let end = Instant::now() + Duration::from_secs(30);
        loop {
            let (code, words) = self.shell(ASK);
            if words != LATE || Instant::now() > end {
                assert_eq!(code, Some(0), "{words}");
                return words;
            }
        }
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
fn claude_hears_when_to_ask_and_the_first_question_makes_the_map() {
    let one = Session::new();
    let before = one.changed();
    assert_eq!(one.begins(), WORDS);
    assert_eq!((one.made(), one.home.path("store/maps").exists()), (0, false), "nobody asked it yet");
    assert_eq!(one.asks(), "parse_url is called in: main.c \n");
    assert_eq!(one.shell(ASK), (Some(0), "parse_url is called in: main.c \n".into()));
    let refused = one.shell("mapper install");
    assert_eq!(refused, (Some(2), "mapper: here it answers only callers\n".into()));
    assert_eq!((one.made(), one.changed()), (1, before), "one map, and nothing new in the project");
    let ledger = std::fs::read_to_string(one.home.path("store/ledger.tsv")).unwrap();
    assert!(ledger.lines().all(|line| line.ends_with("\tmapper\t-\t-\tgiven\t-")), "{ledger}");
    assert!(!ledger.is_empty() && !ledger.contains("parse_url"), "{ledger}");
}

#[test]
fn each_function_that_is_on_adds_its_own_question() {
    let one = Session::new();
    one.home.say(&["switch", "mapper.who-calls", "on"]);
    let both = "two levels (`mapper callers NAME`), and one level (`mapper callers NAME`)";
    assert_eq!(one.begins(), format!("This code has a map. Ask it only for {both}."));
    one.home.say(&["switch", "mapper.what-breaks", "off"]);
    assert_eq!(one.begins(), format!("This code has a map. Ask it only for {both}."), "this session keeps its choice");
    let next = one.next();
    assert_eq!(next.begins(), "This code has a map. Ask it only for one level (`mapper callers NAME`).");
    next.home.say(&["switch", "mapper.who-calls", "off"]);
    assert_eq!(Session { name: "third", ..next }.begins(), "");
}

#[test]
fn the_words_of_another_tool_come_first_and_stay_as_they_are() {
    for (said, wanted) in [
        ("Be brief.", format!("Be brief.\n\n{WORDS}")),
        (
            "{\"systemMessage\": \"on\", \"hookSpecificOutput\": {\"hookEventName\": \"SessionStart\", \"additionalContext\": \"Be brief.\"}}",
            json!({"systemMessage": "on", "hookSpecificOutput":
                {"hookEventName": "SessionStart", "additionalContext": format!("Be brief.\n\n{WORDS}")}})
            .to_string(),
        ),
    ] {
        let one = Session::new();
        one.home.command("speaker", &format!("[ \"$1\" = --version ] && echo 'speaker 1' && exit\necho '{said}'"));
        let unit = one.home.write(
            "speaker.toml",
            "unit = \"speaker\"\nversion = \"1\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\n\
             needs = [{ program = \"speaker\", starts = \"speaker 1\" }]\n\
             [[function]]\nname = \"brief\"\nwhat = \"an invented voice\"\ncategory = \"What Claude writes\"\nway = \"session\"\ncall = [\"{speaker}\"]\n",
        );
        one.home.say(&["unit", "add", text(&unit)]);
        one.home.say(&["switch", "speaker.brief", "on"]);
        assert_eq!(one.begins(), wanted);
    }
}

#[test]
fn an_old_map_is_never_used_and_the_next_question_makes_a_new_one() {
    let one = Session::told();
    one.asks();
    one.home.write("work/more.c", "parse_url\n");
    one.home.write("work/.git/slow", "4");
    assert_eq!(one.shell(ASK), (Some(1), LATE.into()), "the new map is not ready, and the old one does not answer");
    std::fs::remove_file(one.home.path("work/.git/slow")).unwrap();
    assert_eq!(one.asks(), "parse_url is called in: main.c more.c \n");
    assert_eq!(one.made(), 2, "each map is made once");
    std::fs::remove_file(one.home.path("work/more.c")).unwrap();
    assert_eq!(one.asks(), "parse_url is called in: main.c \n", "a file that is gone");
}

#[test]
fn a_copied_project_keeps_its_map() {
    let one = Session::told();
    one.home.write("work/new.c", "parse_url\n");
    let said = one.asks();
    let [work, copy] = ["work", "copy"].map(|name| one.home.path(name));
    let index = std::fs::read(work.join(".git/index")).unwrap();
    for (from, to) in [(&work, &copy), (&copy, &work)] {
        assert!(std::process::Command::new("cp").arg("-a").args([from, to]).status().unwrap().success());
        std::fs::remove_dir_all(from).unwrap();
    }
    assert_eq!((one.shell(ASK), one.made()), ((Some(0), said), 1), "the same files need no new map");
    assert!(std::fs::read(work.join(".git/index")).unwrap() == index, "nothing is written into the project");
    one.home.write("work/main.c", "parse_uri\n");
    one.asks();
    assert_eq!(one.made(), 2, "the same length and other words");
}

#[test]
fn a_map_counts_only_when_the_code_stood_still() {
    let one = Session::told();
    one.home.write("work/.git/slow", "4");
    assert_eq!(one.shell(ASK).1, LATE);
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
    let one = Session::told();
    one.home.write("work/.git/broken", "");
    assert_eq!(one.shell(ASK), (Some(1), NONE.into()));
    let list = one.home.say(&["list"]);
    let words = format!("There is no map of {}: it is broken\n", one.home.path("work").display());
    assert!(list.ends_with(&words), "{list}");
    std::fs::remove_file(one.home.path("work/.git/broken")).unwrap();
    assert_eq!((one.shell(ASK), one.made()), ((Some(1), NONE.into()), 0), "the same code is not tried again");
    let next = one.next();
    assert_eq!(next.begins(), "", "and the next session does not hear of it");
    next.home.write("work/more.c", "parse_url\n");
    assert_eq!(next.begins(), WORDS);
    next.asks();
    assert!(!next.home.say(&["list"]).contains("There is no map"));
}

#[test]
fn a_map_that_takes_too_long_is_given_up() {
    let one = Session::new();
    let place = one.home.path("store/units/mapper@1.0/unit.toml");
    let kept = std::fs::read_to_string(demo("mapper.toml")).unwrap();
    let slow = kept.replace("make_seconds = 20", "make_seconds = 1");
    let slow = slow.replace("\"{unit}/tool/mapper\"", "\"-c\", \"sleep 1; exit 124\"");
    assert_ne!(kept, slow);
    std::fs::write(&place, &slow).unwrap();
    assert_eq!(one.begins(), "", "somebody changed the description of the tool");
    let slow = one.home.write("slow.toml", slow);
    one.home.say(&["unit", "add", text(&slow), "--from", text(&demo(""))]);
    let next = one.next();
    assert_eq!((next.begins(), next.shell(ASK).1), (WORDS.into(), NONE.into()));
    let list = next.home.say(&["list"]);
    assert!(list.contains("it took longer than 1 seconds"), "{list}");
}

#[test]
fn a_folder_that_the_test_did_not_have_costs_nothing() {
    let one = Session::new();
    let quiet = |why: &str| {
        assert_eq!((one.begins(), one.home.path("shell").exists()), (String::new(), false), "{why}");
    };
    std::fs::rename(one.home.path("work/main.c"), one.home.path("work/main.txt")).unwrap();
    assert!(one.home.start("git").args(["add", "-A", "."]).output().unwrap().status.success());
    quiet("no code");
    std::fs::rename(one.home.path("work/main.txt"), one.home.path("work/main.c")).unwrap();
    std::fs::rename(one.home.path("work/.git"), one.home.path("git")).unwrap();
    one.home.write("work/.git", "gitdir: /nowhere\n");
    quiet("no git");
    std::fs::remove_file(one.home.path("work/.git")).unwrap();
    std::fs::rename(one.home.path("git"), one.home.path("work/.git")).unwrap();
    std::fs::create_dir(one.home.path("work/mapper-out")).unwrap();
    quiet("the person uses the tool alone");
    std::fs::remove_dir(one.home.path("work/mapper-out")).unwrap();
    assert_eq!(one.begins(), WORDS);
    one.asks();
}

#[test]
fn a_changed_file_of_the_tool_ends_it() {
    let one = Session::told();
    one.home.write("store/units/mapper@1.0/files/tool/more", "a file that nobody checked");
    assert!(one.home.say(&["list"]).contains("changed since it was added"), "the whole folder counts");
    let (code, _) = one.shell(ASK);
    assert_eq!((code, one.made()), (Some(1), 0), "and it is checked before each map");
}

#[test]
fn without_the_program_of_the_container_the_code_is_searched() {
    let one = Session::told();
    let kept = one.home.path("bin/mapper-box");
    std::fs::rename(&kept, one.home.path("mapper-box")).unwrap();
    assert_eq!(one.shell(ASK).0, Some(127), "it is gone");
    assert_eq!(one.next().begins(), "");
}

#[test]
fn off_counts_at_once_and_the_own_tool_of_the_person_runs_again() {
    let one = Session::told();
    one.home.command("mapper", "echo \"my own mapper: $*\"");
    assert_eq!(one.asks(), "parse_url is called in: main.c \n");
    assert_eq!(one.shell("mapper install").1, "my own mapper: install\n", "no question to the map");
    one.home.say(&["off"]);
    assert_eq!(one.begins(), "");
    assert_eq!(one.shell(ASK).1, "my own mapper: callers parse_url\n");
    std::fs::remove_file(one.home.path("bin/mapper")).unwrap();
    assert_eq!(one.shell(ASK), (Some(127), "mapper: command not found\n".into()));
    one.home.say(&["on"]);
    assert_eq!(one.shell(ASK).0, Some(0));
    one.home.say(&["unit", "remove", "mapper"]);
    assert!(!one.home.path("store/maps/mapper").exists(), "the maps go with the tool");
    assert_eq!(one.begins(), "");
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
fn the_words_about_graphify_are_these() {
    let place = Path::new(env!("CARGO_MANIFEST_DIR")).join("units/graphify.toml");
    let unit: toml::Value = toml::from_str(&std::fs::read_to_string(place).unwrap()).unwrap();
    let says = |name: &str| {
        let mut all = unit["function"].as_array().unwrap().iter();
        all.find(|f| f["name"].as_str() == Some(name)).unwrap()["says"].as_str().unwrap()
    };
    let words = unit["map"]["words"].as_str().unwrap();
    assert_eq!(
        words.replace("{questions}", &format!("{}, and {}", says("what-breaks"), says("how-reaches"))),
        "This code has a map of its calls. Ask it before you search, but only for what breaks when a function changes, \
         so its callers and theirs (`graphify callers NAME --depth 2`), and how one function reaches another \
         (`graphify chain FROM TO`). For everything else search as usual."
    );
    let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/GRAPHIFY.md")).unwrap();
    let told = format!("{}, and {}", says("what-breaks"), says("how-reaches"));
    assert!(page.contains(&words.replace("{questions}", &told)), "the page quotes other words");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let table = std::fs::read_to_string(root.join("tables/today.tsv")).unwrap();
    let row = |kind: &str, id: &str| {
        let start = format!("{kind}\t{id}\t");
        table.lines().find(|line| line.starts_with(&start)).unwrap().split('\t').collect::<Vec<_>>()
    };
    let why = row("switch", "graphify.what-breaks")[9];
    let saving = why.strip_prefix("Whole jobs cost ").unwrap().split(' ').next().unwrap();
    let right = row("right", "graphify.what-breaks");
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains(&format!("<!-- made: map -->{saving}<!-- /made -->")), "the README has another saving");
    assert!(page.contains(&format!("| {saving} less |")), "the page has another saving");
    assert!(page.contains(&format!("| {} and {} of {} |", right[3], right[4], right[5])), "the page has other answers");
}

#[test]
fn each_line_of_the_map_to_claude_stays_short() {
    let one = Session::told();
    let most = |line: &str, most: usize| {
        let (_, said) = one.shell(line);
        assert!(!said.is_empty() && said.len() <= most, "{} letters: {said}", said.len());
    };
    most("mapper install", "mapper: here it answers only callers\n".len());
    most("unset SETSUZOKU_SESSION; mapper callers x", "mapper: command not found\n".len());
    one.home.write("work/.git/slow", "4");
    most(ASK, 53);
    one.home.write("work/.git/broken", "");
    std::fs::remove_file(one.home.path("work/.git/slow")).unwrap();
    let end = Instant::now() + Duration::from_secs(20);
    while one.shell(ASK).1 != NONE && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(100));
    }
    most(ASK, 57);
}
