//! `start`: the measured set in one go, with invented tools and a stand-in for the download.

mod common;

use common::{Home, NAME, PROGRAM, sum, text};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::path::Path;
use std::process::{Command, Output};

const FILTER: &str =
    "way = \"filter\"\noutput = { kind = \"text\", least = 2, most = 100000 }\ncall = [\"{unit}/tool\"]";
const JSON: &str = "way = \"paste\"\noutput = { kind = \"json\", least = 2, most = 100000 }\ncall = [\"{unit}/tool\"]";
const PAGE: &str = "way = \"paste\"\noutput = { kind = \"html\", least = 2, most = 100000 }\ncall = [\"{unit}/tool\"]";
const CODE: &str =
    "way = \"paste\"\noutput = { kind = \"javascript\", least = 2, most = 100000 }\ncall = [\"{unit}/tool\"]";
const OTHER: &str = if cfg!(target_arch = "x86_64") { "aarch64" } else { "x86_64" };

/// A program with its own descriptions, table and set, as a package brings them, and a `curl` that copies files.
struct Shop {
    home: Home,
    table: String,
    lines: usize,
}

impl Shop {
    /// `won` is proven, `read` is read as well, `page` leaves something out; these are the set. `code` and `second` save
    /// and leave something out for one other kind of text, `third` does it for web pages, and `lost` lost.
    fn new() -> Shop {
        let mut shop = Shop::empty();
        shop.tool("won", JSON, "on", "proven", "Whole jobs cost 8% less, a typical one 7% less.");
        shop.tool(
            "read",
            &format!("command = [\"show\"]\n{FILTER}"),
            "off",
            "read-as-well",
            "Claude reads it as well.",
        );
        shop.tool("page", PAGE, "off", "named-loss", "Won with a named loss.");
        shop.loss("page", "2 of 9 links are missing", "-40.0");
        shop.tool("code", CODE, "off", "named-loss", "Won with a named loss.");
        shop.loss("code", "3 of 9 names are missing", "-20.0");
        shop.tool("second", CODE, "off", "named-loss", "Won with a named loss.");
        shop.loss("second", "4 of 9 names are missing", "-10.0");
        shop.tool("third", PAGE, "off", "named-loss", "Won with a named loss.");
        shop.loss("third", "9 of 9 links are missing", "-50.0");
        shop.tool("lost", &format!("command = [\"tell\"]\n{FILTER}"), "off", "no-saving", "No saving is proven.");
        shop.finish(&["won.f", "read.f", "page.f"]);
        shop
    }

    fn empty() -> Shop {
        let home = Home::new();
        std::fs::create_dir_all(home.path("app/units")).unwrap();
        std::fs::create_dir_all(home.path("net")).unwrap();
        assert!(Command::new("cp").arg(PROGRAM).arg(home.path("app").join(NAME)).status().unwrap().success());
        let net = home.path("net");
        home.command(
            "curl",
            &format!(
                "while [ $# -gt 1 ]; do [ \"$1\" = -o ] && to=$2; shift; done\necho \"${{1##*/}}\" >> {0}/asked\n\
                 cp \"{0}/${{1##*/}}\" \"$to\" 2> /dev/null || {{ echo 'no network' >&2; exit 6; }}",
                text(&net)
            ),
        );
        Shop { home, table: String::new(), lines: 0 }
    }

    fn tool(&mut self, name: &str, entry: &str, state: &str, reason: &str, why: &str) {
        let program = format!("#!/bin/sh\n: {name}\nprintf 1\n");
        self.home.write(&format!("net/{name}"), &program);
        let hash = sum(program.as_bytes());
        self.home.write(
            &format!("app/units/{name}.toml"),
            format!(
                "unit = \"{name}\"\nversion = \"1\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\nbytes = 1500\n\
                 files = [\"tool\"]\n[source]\nkind = \"file\"\nurl = \"https://example.invalid/{name}\"\nhash = \"{hash}\"\n\
                 [[function]]\nname = \"f\"\ntitle = \"the way {name}\"\nwhat = \"invented\"\ncategory = \"Code\"\n{entry}\n"
            ),
        );
        self.table += &format!("switch\t{name}.f\tCode\t1\t{hash}\t{state}\tinvented\t9\t{reason}\t{why}\n");
        self.lines += 1;
    }

    fn loss(&mut self, name: &str, loss: &str, change: &str) {
        self.table +=
            &format!("loss\t{name}.f\tinvented {name}\t{loss}\t{change}\t{change}\t9\tjobs\ta recording\tinvented\n");
        self.lines += 1;
    }

    fn finish(&self, set: &[&str]) {
        let head = "choice-table\t1\nversion\tone\nkind\tinvented\nfrom\ta test\nrecorded\t-\nwhole\t-\n";
        self.home.write("app/table.tsv", format!("{head}{}end\t{}\n", self.table, self.lines));
        let ways: String = set.iter().map(|way| format!("way\t{way}\n")).collect();
        self.home.write(
            "app/start.tsv",
            format!(
                "start-set\t1\ntest\tthe-test\nprice\t-10.8\t-9.5\nright\t143\t143\t144\n{ways}end\t{}\n",
                set.len()
            ),
        );
    }

    fn command(&self, words: &[&str]) -> Command {
        let mut command = self.home.start(self.home.path("app").join(NAME));
        command.args(words);
        command
    }

    fn ask(&self, words: &[&str]) -> Output {
        self.command(words).output().unwrap()
    }

    fn say(&self, words: &[&str]) -> String {
        let done = self.ask(words);
        assert!(done.status.success(), "{words:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    }

    /// Runs `start` in a terminal and types these answers.
    fn answer(&self, answers: &str) -> String {
        let (mut ours, mut theirs) = (0, 0);
        let none = std::ptr::null_mut();
        assert_eq!(unsafe { libc::openpty(&mut ours, &mut theirs, none, none.cast(), none.cast()) }, 0);
        let (mut ours, theirs) = unsafe { (std::fs::File::from_raw_fd(ours), std::fs::File::from_raw_fd(theirs)) };
        let mut command = self.command(&["start"]);
        command.stdin(theirs.try_clone().unwrap()).stdout(theirs);
        let mut child = command.spawn().unwrap();
        drop(command);
        ours.write_all(answers.as_bytes()).unwrap();
        let mut said = Vec::new();
        let mut part = [0; 4096];
        while let Ok(got @ 1..) = ours.read(&mut part) {
            said.extend(&part[..got]);
        }
        assert!(child.wait().unwrap().success());
        String::from_utf8(said).unwrap().replace("\r\n", "\n")
    }

    fn on(&self) -> Vec<String> {
        let list = self.say(&["list"]);
        let mut on: Vec<String> =
            list.lines().filter_map(|l| Some(l.strip_prefix("on  ")?.split(' ').next()?.to_string())).collect();
        on.sort();
        on
    }

    fn asked(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.home.path("net/asked")).unwrap_or_default();
        let _ = std::fs::remove_file(self.home.path("net/asked"));
        text.lines().map(String::from).collect()
    }

    /// Every file of the store with its bytes.
    fn kept(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(folder: &Path, into: &mut BTreeMap<String, Vec<u8>>) {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, into)
                } else {
                    drop(into.insert(text(&path).into(), std::fs::read(&path).unwrap()))
                }
            }
        }
        let mut all = BTreeMap::new();
        walk(&self.home.path("store"), &mut all);
        all
    }
}

#[test]
fn a_fresh_home_gets_the_set_without_the_losses_when_nobody_can_be_asked() {
    let shop = Shop::new();
    assert!(shop.say(&["list"]).starts_with(&format!("{NAME} start\n")), "the one command comes first");
    let said = shop.say(&["start"]);
    assert_eq!(shop.on(), ["read.f", "won.f"]);
    assert_eq!(shop.asked(), ["read", "won"]);
    let list = said.find("won 1, 2 KB from example.invalid").expect("the size and the place");
    assert!(list < said.find("won: here").unwrap(), "the list comes before the download: {said}");
    assert!(said.contains("the way won: whole jobs cost 8% less"), "{said}");
    assert!(said.contains("no saving is proven for any of them alone:\n  read 1"), "{said}");
    for part in [
        "leaves out 2 of 9 links\n",
        "The 11% less above does not include any of these:\n  code 1",
        "2 of the 3 ways of the test are on.",
        &format!("{NAME} unit add page && {NAME} accept 'page.f: 2 of 9 links are missing'"),
        &format!("{NAME} unit add code && {NAME} accept 'code.f: 3 of 9 names are missing'"),
    ] {
        assert!(said.contains(part), "{part}\n\n{said}");
    }
    for name in ["second", "third", "lost"] {
        assert!(!said.contains(&format!("the way {name}")), "{name} is not offered: {said}");
    }
    let settings = shop.home.path("home/.claude/settings.json");
    assert!(!settings.exists(), "only the setup writes there");
    let list = shop.say(&["list"]);
    assert!(list.contains("Code, on because the whole set was measured together\n\non  read.f"), "{list}");
    assert!(list.contains("measured together in the-test. No saving is proven for this way alone."), "{list}");
    assert!(list.contains("\nSaves, asks you first\n"), "{list}");
    assert!(list.contains("ask code.f") && list.contains("ask page.f"), "{list}");
}

#[test]
fn the_printed_command_turns_a_way_on() {
    let shop = Shop::new();
    shop.say(&["start"]);
    shop.say(&["unit", "add", "page"]);
    shop.say(&["accept", "page.f: 2 of 9 links are missing"]);
    assert_eq!(shop.on(), ["page.f", "read.f", "won.f"]);
    assert!(!shop.say(&["start"]).contains("accept 'page.f"));
}

#[test]
fn a_second_run_changes_nothing() {
    let shop = Shop::new();
    shop.say(&["start"]);
    let (kept, _) = (shop.kept(), shop.asked());
    assert!(shop.say(&["start"]).contains("Everything was right already. Nothing was changed."));
    assert!(kept == shop.kept(), "a second run wrote something");
    assert_eq!(shop.asked(), [""; 0]);
}

#[test]
fn a_person_says_yes_once_and_then_to_each_loss() {
    let shop = Shop::new();
    let said = shop.answer("n\n");
    assert!(said.contains("Nothing was changed.") && shop.asked().is_empty() && shop.kept().is_empty(), "{said}");
    let said = shop.answer("y\ny\n\n");
    assert!(said.contains("whole jobs cost 40% less; leaves out 2 of 9 links.\nTurn it on? [y/N]"), "{said}");
    assert!(said.contains("3 of the 3 ways of the test are on."), "{said}");
    assert_eq!(shop.on(), ["page.f", "read.f", "won.f"], "the normal answer to a loss is no");
    assert_eq!(shop.asked(), ["page", "read", "won"]);
    let said = shop.answer("y\n");
    assert!(said.contains("not in that number: the way code"), "{said}");
    assert_eq!(shop.on(), ["code.f", "page.f", "read.f", "won.f"]);
}

#[test]
fn back_takes_the_whole_start_back() {
    let shop = Shop::new();
    shop.answer("y\ny\ny\n");
    assert_eq!(shop.on().len(), 4);
    assert!(shop.say(&["back"]).starts_with("Undone: start, the set of the-test."));
    assert_eq!(std::fs::read_dir(shop.home.path("store/units")).unwrap().count(), 0);
    assert!(shop.say(&["list"]).contains("No table is in use"));
    shop.asked();
    assert!(shop.say(&["start"]).contains("You took this back before, so nothing was changed."));
    assert!(shop.asked().is_empty());
    shop.answer("\n");
    assert!(shop.on().is_empty(), "after a way back the normal answer is no");
    shop.say(&["start", "--yes"]);
    assert_eq!(shop.on(), ["read.f", "won.f"]);
}

#[test]
fn back_keeps_a_tool_that_was_there_before() {
    let shop = Shop::new();
    shop.say(&["unit", "add", "won"]);
    shop.say(&["table", "use", text(&shop.home.path("app/table.tsv")), "--invented"]);
    shop.say(&["start"]);
    shop.say(&["back"]);
    assert_eq!(shop.on(), ["won.f"]);
}

#[test]
fn a_download_that_fails_does_not_stop_the_others() {
    let shop = Shop::new();
    let program = std::fs::read(shop.home.path("net/read")).unwrap();
    std::fs::remove_file(shop.home.path("net/read")).unwrap();
    let done = shop.ask(&["start"]);
    let said = String::from_utf8_lossy(&done.stdout).into_owned();
    assert_eq!(done.status.code(), Some(1), "{said}");
    assert!(said.contains("read: NOT added: curl failed: no network\n") && said.contains("won: here"), "{said}");
    assert!(String::from_utf8_lossy(&done.stderr).contains("not added: read."));
    assert_eq!(shop.on(), ["won.f"]);
    shop.home.write("net/read", "something else");
    assert!(String::from_utf8_lossy(&shop.ask(&["start"]).stdout).contains("the download has another hash"));
    shop.home.write("net/read", program);
    shop.asked();
    shop.say(&["start"]);
    assert_eq!(shop.asked(), ["read"]);
    assert_eq!(shop.on(), ["read.f", "won.f"]);
    shop.say(&["back"]);
    assert_eq!(std::fs::read_dir(shop.home.path("store/units")).unwrap().count(), 0);
}

#[test]
fn what_a_person_chose_before_stays() {
    let shop = Shop::new();
    shop.answer("y\ny\n\n");
    shop.say(&["switch", "won.f", "off"]);
    shop.say(&["switch", "read.f", "off"]);
    let said = shop.say(&["start"]);
    assert!(said.contains("stays as it is: you switched it off"), "{said}");
    assert_eq!(shop.on(), ["page.f"]);
    shop.say(&["unit", "remove", "won"]);
    shop.say(&["switch", "read.f", "auto"]);
    shop.asked();
    assert!(shop.say(&["start"]).contains("won 1, left out: you took it away."));
    assert!(shop.asked().is_empty());
    assert_eq!(shop.on(), ["page.f", "read.f"], "auto gives the way back to the set");
}

#[test]
fn a_way_that_a_person_turned_on_keeps_its_command() {
    let mut shop = Shop::empty();
    shop.tool("read", &format!("command = [\"show\"]\n{FILTER}"), "off", "read-as-well", "Claude reads it as well.");
    shop.tool("own", &format!("command = [\"show\"]\n{FILTER}"), "off", "no-saving", "No saving is proven.");
    shop.finish(&["read.f"]);
    shop.say(&["unit", "add", "own"]);
    shop.say(&["switch", "own.f", "on"]);
    assert!(shop.say(&["start"]).contains("stays as it is: own.f is on for the same thing"));
    assert_eq!(shop.on(), ["own.f"]);
    let shop = Shop::new();
    shop.say(&["start"]);
    shop.say(&["unit", "add", "lost"]);
    shop.say(&["switch", "lost.f", "on"]);
    assert_eq!(shop.on(), ["lost.f", "read.f", "won.f"]);
}

#[test]
fn a_tool_that_cannot_run_here_is_named_and_not_downloaded() {
    let mut shop = Shop::empty();
    shop.tool("won", JSON, "on", "proven", "Whole jobs cost 8% less, a typical one 7% less.");
    for name in ["chip", "needy"] {
        let entry = format!("command = [\"{name}\"]\n{FILTER}");
        shop.tool(name, &entry, "off", "read-as-well", "Claude reads it as well.");
    }
    shop.finish(&["won.f", "chip.f", "needy.f"]);
    for (name, line) in [
        ("chip", format!("processor = \"{OTHER}\"")),
        ("needy", "needs = [{ program = \"no-such\", starts = \"1\" }]".into()),
    ] {
        let place = shop.home.path(&format!("app/units/{name}.toml"));
        let unit = std::fs::read_to_string(&place).unwrap().replace("bytes = 1500", &line);
        std::fs::write(place, unit).unwrap();
    }
    let said = shop.say(&["start"]);
    assert!(said.contains(&format!("chip 1, left out: chip 1 is a program for {OTHER} processors")), "{said}");
    assert!(said.contains("needy 1, left out: no-such is not installed"), "{said}");
    assert_eq!(shop.asked(), ["won"]);
    assert_eq!(shop.on(), ["won.f"]);
    let refused = shop.ask(&["unit", "add", "chip"]);
    assert!(!refused.status.success() && shop.asked().is_empty(), "the download is not even started");
    shop.say(&["back"]);
    assert_eq!(std::fs::read_dir(shop.home.path("store/units")).unwrap().count(), 0);
}

#[test]
fn a_new_table_that_finds_a_loss_ends_the_set_for_that_way() {
    let shop = Shop::new();
    shop.say(&["start"]);
    let table = std::fs::read_to_string(shop.home.path("app/table.tsv")).unwrap();
    let worse = table.replace("read-as-well\tClaude reads it as well.", "read-worse\tClaude does not read it as well.");
    let worse = shop.home.write("worse.tsv", worse.replace("version\tone", "version\ttwo"));
    shop.say(&["table", "use", text(&worse), "--invented"]);
    assert_eq!(shop.on(), ["won.f"]);
    assert!(shop.say(&["start"]).contains("stays as it is: Claude does not read it as well."));
}

#[test]
fn the_plugin_names_the_one_command_once_and_downloads_nothing() {
    let shop = Shop::new();
    let hook = || {
        let news = shop.home.write("news", r#"{"session_id":"s","hook_event_name":"SessionStart"}"#);
        let mut hook = shop.command(&["hook", "start", "--plugin"]);
        String::from_utf8(hook.stdin(std::fs::File::open(news).unwrap()).output().unwrap().stdout).unwrap()
    };
    let said = hook();
    assert!(said.starts_with("{\"systemMessage\":") && said.contains(&format!("{NAME} start\"")), "{said}");
    assert_eq!(hook(), "");
    assert!(shop.asked().is_empty());
    let shop = Shop::new();
    shop.say(&["start"]);
    let news = shop.home.write("news", r#"{"session_id":"s","hook_event_name":"SessionStart"}"#);
    let mut hook = shop.command(&["hook", "start", "--plugin"]);
    assert!(hook.stdin(std::fs::File::open(news).unwrap()).output().unwrap().stdout.is_empty());
}

#[test]
fn the_page_shows_the_one_command_while_something_is_missing() {
    let shop = Shop::new();
    let page = || {
        shop.say(&["page"]);
        std::fs::read_to_string(shop.home.path("store/page.html")).unwrap()
    };
    let all = page();
    let card = all.split("id=\"start\"").nth(1).expect("the card").split("</section>").next().unwrap();
    assert!(card.contains(&format!("<code class=\"cmd\">{NAME} start</code>")), "{card}");
    assert!(card.contains("the way won") && card.contains("8% less"), "{card}");
    assert!(
        card.contains("Measured together 1") && card.contains("No saving is proven for one of these alone."),
        "{card}"
    );
    assert!(all.contains("Saves, asks you first"));
    shop.say(&["start"]);
    let all = page();
    assert!(!all.contains("id=\"start\""));
    assert!(all.contains("As a set") && all.contains("no saving is proven for it alone"));
    let asks = all.split("id=\"asks\"").nth(1).unwrap().split("</section>").next().unwrap();
    assert!(asks.contains("the way page"), "{asks}");
    assert!(asks.contains(&format!("{NAME} unit add code")), "{asks}");
}

fn repository(name: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
}

/// The fields of each line of the real table that starts with this word.
fn table_lines<'a>(table: &'a str, kind: &str) -> Vec<Vec<&'a str>> {
    table.lines().map(|line| line.split('\t').collect::<Vec<_>>()).filter(|line| line[0] == kind).collect()
}

fn real_set() -> Vec<String> {
    repository("tables/start.tsv").lines().filter_map(|line| line.strip_prefix("way\t")).map(String::from).collect()
}

#[test]
fn the_set_is_the_one_that_the_test_measured() {
    let set = repository("tables/start.tsv");
    let test = set.lines().find_map(|line| line.strip_prefix("test\t")).unwrap();
    let script = repository(&format!("tests/measured/{test}.sh"));
    let frozen = repository(&format!("tests/measured/{test}.sha256"));
    assert_eq!(sum(script.as_bytes()), frozen[..64], "the script is not the one that the test froze");
    let on = script.lines().find_map(|line| line.strip_prefix("test \"$on\" = \"")).unwrap();
    let measured: Vec<&str> = on.trim_end_matches('"').split_whitespace().collect();
    assert_eq!(real_set(), measured);
}

#[test]
fn the_real_start_shows_every_loss_of_the_set_and_offers_what_else_saves() {
    let shop = Shop::empty();
    for file in std::fs::read_dir("units").unwrap().flatten() {
        std::fs::copy(file.path(), shop.home.path("app/units").join(file.file_name())).unwrap();
    }
    std::fs::copy("tables/today.tsv", shop.home.path("app/table.tsv")).unwrap();
    std::fs::copy("tables/start.tsv", shop.home.path("app/start.tsv")).unwrap();
    let said = String::from_utf8(shop.ask(&["start"]).stdout).unwrap();
    let table = repository("tables/today.tsv");
    let (switches, losses) = (table_lines(&table, "switch"), table_lines(&table, "loss"));
    let loss_of = |id: &str| losses.iter().find(|line| line[1] == id).map(|line| line[3]);
    for id in real_set() {
        let switch = switches.iter().find(|line| line[1] == id).unwrap_or_else(|| panic!("no table line for {id}"));
        match (switch[5], switch[8]) {
            ("on", "proven") | ("off", "read-as-well") => assert_eq!(loss_of(&id), None, "{id}"),
            ("off", "named-loss") => {
                let loss = loss_of(&id).unwrap();
                assert!(said.contains(loss.trim_end_matches(" are missing")), "{id} does not show its loss: {said}");
            }
            other => panic!("{id} is in the set, and the table says {other:?}"),
        }
    }
    let (_, beside) = said.split_once("Saves, asks you first.").unwrap();
    let beside = beside.split("\n\n").next().unwrap();
    let offered: Vec<&str> = losses
        .iter()
        .filter(|line| beside.contains(line[3].trim_end_matches(" are missing")))
        .map(|line| line[1])
        .collect();
    assert_eq!(offered, ["claude-short.four-tools", "esbuild.pasted-js", "log.pasted-log"], "{beside}");
    assert!(!said.contains("listed by name"), "a way that lost is not offered");
}

#[test]
fn the_pages_say_what_the_number_belongs_to() {
    let together = real_set().len() - 4 - 2;
    assert_eq!(together, 11, "the README and the design say eleven");
    for file in ["README.md", "docs/DESIGN.md", "CHANGELOG.md"] {
        let page = repository(file);
        assert!(page.contains(&format!("{NAME} start")), "{file}");
        assert!(page.to_lowercase().contains("eleven") && page.contains("measured together"), "{file}");
        assert!(page.contains("no saving is proven for any of them alone"), "{file}");
    }
    let bytes = |name: &str| repository(&format!("units/{name}.toml")).contains("\nbytes = ");
    assert!(real_set().iter().all(|id| bytes(id.split('.').next().unwrap())), "a tool of the set has no size");
}
