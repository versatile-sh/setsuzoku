//! What `gain` says, and what differs by the way that the program was installed.

mod common;

use common::{Home, NAME, PROGRAM, Tool, sum, text};
use std::path::Path;

const FILTER: &str = "way = \"filter\"\ncommand = [\"show\"]\noutput = { kind = \"json\", least = 2, most = 100000 }\n\
    wait_ms = 20000\ncall = [\"{unit}/tool\"]";
const PLUGIN: &str = include_str!("../packaging/plugin/hooks.json");
const START: &str = r#"{"session_id":"s","hook_event_name":"SessionStart"}"#;

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

fn counted(home: &Home) {
    let at = now();
    let old = at - 40 * 86_400;
    home.write(
        "store/ledger.tsv",
        format!(
            "day\t2026-01-02\tlists.find\t1\t2\t1\t0\t4000\t3000\t9\n\
             {old}\tjq.pasted-json\t20000\t8000\tshorter\t7\n\
             {at}\tjq.pasted-json\t10000\t6000\tshorter\t7\n\
             {at}\tlists.find\t2000\t2000\tsame\t7\t2100\n\
             {at}\trtk.ls\t-\t500\tgiven\t7\n"
        ),
    );
}

#[test]
fn gain_says_today_and_all_time_in_a_few_short_lines() {
    let home = Home::new();
    counted(&home);
    assert_eq!(
        home.say(&["gain"]),
        "Today     1 of 2 calls got shorter: 12,000 to 8,000 bytes, 33% less, about 1,000 tokens less\n\
         All time  3 of 7 calls got shorter: 36,000 to 19,000 bytes, 47% less, about 4,250 tokens less\n\
         Best      jq.pasted-json, 16,000 bytes less in all\n\
         No help   lists.find, the original was given in 4 of 5 calls\n\
         Left out  1 of 8 calls, because the size of the original is not known\n\
         Tokens are an estimate, 4 bytes to a token. More: setsuzoku page\n"
    );
    assert_eq!(home.say(&["gain", "--line"]), "setsuzoku: 33% less to read in 2 calls today\n");
    let said = home.say(&["gain", "--json"]);
    for part in [
        r#""all_time":{"calls":7,"shorter":3,"original_given":4,"size_not_known":1,"bytes_before":36000,"bytes_after":19000,"tokens_less_estimate":4250}"#,
        r#""way":"jq.pasted-json""#,
        r#""way":"lists.find""#,
        r#""ledger_is_on":true"#,
    ] {
        assert!(said.contains(part), "{said}");
    }
}

#[test]
fn gain_says_a_loss_as_clearly_as_a_gain() {
    let home = Home::new();
    home.write("store/ledger.tsv", format!("{}\tbad.way\t1000\t1500\tshorter\t7\n", now()));
    let said = home.say(&["gain"]);
    assert!(said.contains("50% more, about 125 tokens more"), "{said}");
    assert!(said.contains("No help   bad.way, 500 bytes more in all") && !said.contains("Best"), "{said}");
    assert_eq!(home.say(&["gain", "--line"]), "setsuzoku: 50% more to read in 1 call today\n");
}

#[test]
fn an_empty_ledger_gets_one_line_and_an_empty_status_line() {
    let home = Home::new();
    assert_eq!(home.say(&["gain"]), "Nothing was counted yet.\n");
    assert_eq!(home.say(&["gain", "--line"]), "");
    assert!(home.say(&["gain", "--json"]).contains(r#""best":null,"no_help":null"#));
    home.say(&["ledger", "off"]);
    assert_eq!(home.say(&["gain"]), "The ledger is off, so new calls are not counted.\n");
    assert!(!home.path("store/ledger.tsv").exists());
}

/// Puts a copy of the program at a place, with or without the files that a package brings.
fn placed(home: &Home, program: &str, files: &str) -> String {
    let place = home.path(program);
    std::fs::create_dir_all(place.parent().unwrap()).unwrap();
    let copied = std::process::Command::new("cp").arg(PROGRAM).arg(&place).status().unwrap();
    assert!(copied.success());
    std::fs::create_dir_all(home.path(files).join("units")).unwrap();
    std::fs::copy("units/wc-short.toml", home.path(files).join("units/wc-short.toml")).unwrap();
    std::fs::copy("tables/today.tsv", home.path(files).join("table.tsv")).unwrap();
    text(&place).to_string()
}

#[test]
fn a_plain_name_and_no_table_take_what_came_with_the_program() {
    let own = format!("got/{NAME}");
    let store = format!("bin/{NAME}");
    let share = format!("prefix/bin/{NAME}");
    let package = format!("package/Linux-x86_64/{NAME}");
    let shared = format!("prefix/share/{NAME}");
    let earlier = format!("home/.local/share/{NAME}-start");
    for (program, files) in
        [(own.as_str(), "got"), (&package, "package"), (&share, &shared), (&store, "store/start"), (&store, &earlier)]
    {
        let home = Home::new();
        let program = placed(&home, program, files);
        let say = |words: &[&str]| {
            let done = home.start(&program).args(words).output().unwrap();
            (done.status.success(), String::from_utf8_lossy(&[done.stdout, done.stderr].concat()).into_owned())
        };
        let (worked, said) = say(&["unit", "add", "wc-short"]);
        assert!(worked && said.contains("wc-short.lines"), "{files}: {said}");
        assert!(say(&["table", "use"]).0, "{files}");
        assert!(say(&["list"]).1.contains("proven"), "{files}");
        let (worked, said) = say(&["unit", "add", "nothing"]);
        assert!(!worked && said.contains("There are: wc-short"), "{files}: {said}");
    }
    assert!(Home::new().refused(&["table", "use"]).contains("did not come with this program"));
}

/// The first 20 bytes of a program of Linux for a processor.
fn program_for(machine: u8) -> Vec<u8> {
    let mut head = b"\x7fELF".to_vec();
    head.resize(20, 0);
    head[18] = machine;
    head
}

#[test]
fn a_tool_for_another_processor_is_refused_and_leaves_nothing() {
    let (mine, other, name) = match std::env::consts::ARCH {
        "aarch64" => (183, 62, "x86_64"),
        _ => (62, 183, "aarch64"),
    };
    for (machine, fits) in [(mine, true), (other, false)] {
        let home = Home::new();
        let program = home.write("tool", program_for(machine));
        let hash = sum(&program_for(machine));
        let unit = home.write(
            "tool.toml",
            format!(
                "unit = \"tool\"\nversion = \"1\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\nfiles = [\"tool\"]\n\
                 [source]\nkind = \"file\"\nurl = \"https://example.invalid/tool\"\nhash = \"{hash}\"\n\
                 [[function]]\nname = \"f\"\nwhat = \"an invented function\"\ncategory = \"Code\"\n{FILTER}\n"
            ),
        );
        let done = home.ask(&["unit", "add", text(&unit), "--from", text(&program)]);
        assert_eq!(done.status.success(), fits);
        if !fits {
            let said = String::from_utf8(done.stderr).unwrap();
            assert!(said.contains(&format!("a program for {name} processors")), "{said}");
            assert_eq!(std::fs::read_dir(home.path("store/units")).unwrap().count(), 0);
        }
    }
}

fn after(home: &Home) -> String {
    format!(
        r#"{{"session_id":"s","cwd":"{}","tool_name":"Bash","tool_input":{{"command":"show"}},"duration_ms":5,"tool_response":{{"stdout":"[1, 2, 3]","stderr":""}}}}"#,
        text(&home.path("work"))
    )
}

fn plugin(home: &Home, which: &str, news: &str) -> String {
    let news = home.write("news", news);
    let mut hook = home.start(PROGRAM);
    let done = hook.args(["hook", which, "--plugin"]).stdin(std::fs::File::open(news).unwrap()).output().unwrap();
    assert!(done.status.success() && done.stderr.is_empty());
    String::from_utf8(done.stdout).unwrap()
}

#[test]
fn the_hooks_of_the_plugin_are_silent_while_those_of_the_setup_are_there() {
    let home = Home::with(&Tool { name: "beta", script: "printf '{}'", entry: FILTER });
    plugin(&home, "start", START);
    assert!(plugin(&home, "after", &after(&home)).contains("updatedToolOutput"));
    home.say(&["setup", "--yes"]);
    assert_eq!(plugin(&home, "after", &after(&home)), "");
    assert!(home.hook("after", &after(&home)).contains("updatedToolOutput"));
    home.say(&["removal", "--yes"]);
    assert!(plugin(&home, "after", &after(&home)).contains("updatedToolOutput"));
}

#[test]
fn a_setup_whose_program_is_gone_does_not_silence_the_plugin() {
    let home = Home::with(&Tool { name: "beta", script: "printf '{}'", entry: FILTER });
    home.say(&["setup", "--yes"]);
    let place = home.path("home/.claude/settings.json");
    let settings = std::fs::read_to_string(&place).unwrap();
    std::fs::write(&place, settings.replace(PROGRAM, &format!("/gone/{NAME}"))).unwrap();
    plugin(&home, "start", START);
    assert!(plugin(&home, "after", &after(&home)).contains("updatedToolOutput"));
}

#[test]
fn the_plugin_asks_for_the_same_events_as_the_setup() {
    let home = Home::with(&Tool { name: "beta", script: "printf '{}'", entry: FILTER });
    for line in [
        "holes: nobody has tested it in whole jobs",
        "skill-prices: it tells you what four skills cost in our test, and Claude reads nothing of it",
    ] {
        home.say(&["accept", line]);
    }
    home.say(&["setup", "--yes"]);
    let read = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap()["hooks"].clone();
    let settings = read(&std::fs::read_to_string(home.path("home/.claude/settings.json")).unwrap());
    let plugin = read(PLUGIN);
    let asks = |hooks: &serde_json::Value| {
        let events = hooks.as_object().unwrap().iter();
        let mut all: Vec<_> = events
            .map(|(event, e)| {
                (event.clone(), e[0]["matcher"].clone().to_string(), e[0]["hooks"][0]["args"][1].clone().to_string())
            })
            .collect();
        all.sort();
        all
    };
    assert_eq!(asks(&settings), asks(&plugin));
}

#[test]
fn with_homebrew_the_settings_name_the_folder_that_stays() {
    let home = Home::new();
    let program = placed(&home, &format!("brew/Cellar/{NAME}/1.0/bin/{NAME}"), "store/start");
    let setup = || {
        let done = home.start(&program).args(["setup", "--anyway"]).output().unwrap();
        String::from_utf8(done.stdout).unwrap()
    };
    assert!(setup().contains(&format!("/Cellar/{NAME}/1.0/")));
    std::fs::create_dir_all(home.path("brew/opt")).unwrap();
    std::os::unix::fs::symlink(Path::new("../Cellar").join(NAME).join("1.0"), home.path("brew/opt").join(NAME))
        .unwrap();
    assert!(setup().contains(&format!("/brew/opt/{NAME}/bin/{NAME}")), "{}", setup());
}
