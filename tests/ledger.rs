//! The ledger of calls and the page about it: what is kept, what never is, and that the call stays as it was.

mod common;

use common::{Home, PROGRAM, Tool, text};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Child, Output, Stdio};
use std::time::{Duration, Instant};

const PASTE: &str = "way = \"paste\"\noutput = { kind = \"json\", least = 2, most = 100000 }\ncall = [\"{unit}/tool\"]\n\
    measured = { test = \"work\", side = \"tool\" }";
const FILTER: &str = "way = \"filter\"\ncommand = [\"show\"]\noutput = { kind = \"json\", least = 2, most = 100000 }\n\
    wait_ms = 20000\ncall = [\"{unit}/tool\"]";
const INSTEAD: &str = "way = \"instead\"\ncommand = [\"show\"]\nflags = []\nonly_reads = true\nexits = [0]\n\
    wait_ms = 20000\ncall = [\"{unit}/tool\"]";
const JSON: &str = "{ \"words\": [ \"one\", \"two\" ] }\n";
const SHORT: &str = "{\"words\":[\"one\",\"two\"]}";

fn tool<'a>(name: &'a str, script: &'a str, entry: &'a str) -> Tool<'a> {
    Tool { name, script, entry }
}

fn start(home: &Home, words: &[&str], given: &[u8]) -> Child {
    let mut command = home.start(PROGRAM);
    command.args(words).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    child.stdin.take().unwrap().write_all(given).unwrap();
    child
}

fn paste(home: &Home, given: &[u8]) -> Output {
    start(home, &["paste"], given).wait_with_output().unwrap()
}

fn ledger(home: &Home) -> PathBuf {
    home.path("store/ledger.tsv")
}

/// The lines of single calls, as their fields.
fn calls(home: &Home) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(ledger(home)).unwrap_or_default();
    text.lines().map(|line| line.split('\t').map(String::from).collect()).collect()
}

/// Calls, bytes before and bytes after of all lines, added up and single.
fn totals(home: &Home) -> [u64; 3] {
    let number = |text: &str| text.parse::<u64>().unwrap_or(0);
    calls(home).iter().fold([0; 3], |[count, before, after], line| match line[0].as_str() {
        "day" => [
            count + line[3..7].iter().map(|n| number(n)).sum::<u64>(),
            before + number(&line[7]),
            after + number(&line[8]),
        ],
        _ => [count + 1, before + number(&line[2]), after + number(&line[3])],
    })
}

fn wait_for(what: impl Fn() -> bool, about: &str) {
    let end = Instant::now() + Duration::from_secs(20);
    while !what() {
        assert!(Instant::now() < end, "{about}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn page(home: &Home) -> String {
    std::fs::read_to_string(home.path("store/page.html")).unwrap_or_default()
}

/// The part of the page about the calls. The part above it names every installed tool and its command.
fn about_calls(home: &Home) -> String {
    page(home).split_once("id=\"use\"").expect("the page has a part about the calls").1.to_string()
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
}

#[test]
fn each_way_of_running_writes_one_line_with_sizes_only() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    assert_eq!(paste(&home, JSON.as_bytes()).stdout, SHORT.as_bytes());
    let lines = calls(&home);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0][1..5], ["alpha.f", &JSON.len().to_string(), &SHORT.len().to_string(), "shorter"]);
    assert!(lines[0][0].parse::<u64>().unwrap() + 60 > now() && lines[0][5].parse::<u64>().is_ok());

    for (script, end) in [("cat; cat <<E\nmore\nE", "same"), ("exit 9", "failed")] {
        let home = Home::with(&tool("alpha", script, PASTE));
        assert_eq!(paste(&home, JSON.as_bytes()).stdout, JSON.as_bytes(), "{script}");
        let size = JSON.len().to_string();
        assert_eq!(calls(&home)[0][2..5], [size.as_str(), size.as_str(), end], "{script}");
    }

    let home = Home::with(&tool("beta", "tr -d ' \\n'", FILTER));
    home.command("show", &format!("printf '%s' '{JSON}'"));
    assert_eq!(home.run(&["show"]).stdout, SHORT.as_bytes());
    assert_eq!(calls(&home)[0][1..5], ["beta.f", &JSON.len().to_string(), &SHORT.len().to_string(), "shorter"]);

    let home = Home::with(&tool("gamma", "printf short", INSTEAD));
    home.command("show", "echo the long original");
    assert_eq!(home.run(&["show"]).stdout, b"short");
    assert_eq!(calls(&home)[0][1..5], ["gamma.f", "-", "5", "given"]);

    let home = Home::with(&tool("gamma", "exit 9", INSTEAD));
    home.command("show", "echo the long original");
    assert_eq!(home.run(&["show"]).stdout, b"the long original\n");
    assert_eq!(calls(&home)[0][1..5], ["gamma.f", "-", "-", "failed"]);
}

#[test]
fn an_output_longer_than_the_original_is_kept_out_and_its_length_is_counted() {
    for way in [PASTE, FILTER] {
        let home = Home::with(&tool("alpha", "cat; printf more!", way));
        let given = match way == PASTE {
            true => paste(&home, JSON.as_bytes()).stdout,
            false => {
                home.command("show", &format!("printf '%s' '{JSON}'"));
                home.run(&["show"]).stdout
            }
        };
        assert_eq!(given, JSON.as_bytes());
        let size = JSON.len().to_string();
        assert_eq!(calls(&home)[0][2..5], [size.as_str(), size.as_str(), "same"]);
        assert_eq!(calls(&home)[0][6..], [(JSON.len() + 5).to_string()]);
        home.say(&["page"]);
        assert!(page(&home).contains("would have been 5 B longer, original given"), "{}", page(&home));
        assert!(page(&home).contains("5 bytes were kept out"), "{}", page(&home));
    }
}

#[test]
fn what_claude_code_reads_after_a_command_is_counted_too() {
    let home = Home::with(&tool("beta", "printf '{}'", FILTER));
    home.hook("start", r#"{"session_id":"s","hook_event_name":"SessionStart"}"#);
    let news = format!(
        r#"{{"session_id":"s","cwd":"{}","tool_name":"Bash","tool_input":{{"command":"show"}},"duration_ms":5,"tool_response":{{"stdout":"[1, 2, 3]","stderr":""}}}}"#,
        text(&home.path("work"))
    );
    assert!(home.hook("after", &news).contains("updatedToolOutput"));
    assert_eq!(calls(&home)[0][1..5], ["beta.f", "9", "2", "shorter"]);
}

#[test]
fn a_secret_in_the_command_the_path_and_the_output_is_in_no_line_and_not_on_the_page() {
    const SECRET: &str = "hunter2-SECRET";
    let home = Home::with(&tool("beta", "tr -d ' \\n'", FILTER));
    let folder = home.path(&format!("work/{SECRET}"));
    std::fs::create_dir_all(&folder).unwrap();
    home.command("show", &format!("printf '{{ \"token\": \"%s\" }}' {SECRET}"));
    let done = home.start(PROGRAM).args(["run", "--", "show", SECRET]).current_dir(&folder).output().unwrap();
    assert!(String::from_utf8_lossy(&done.stdout).contains(SECRET));
    assert_eq!(calls(&home).len(), 1);
    home.say(&["page"]);
    for kept in [std::fs::read_to_string(ledger(&home)).unwrap(), about_calls(&home)] {
        assert!(!kept.contains("SECRET") && !kept.contains("show") && !kept.contains("work/"), "{kept}");
    }
    assert!(!page(&home).contains("SECRET") && !page(&home).contains("work/"), "{}", page(&home));
}

#[test]
fn calls_at_once_are_all_kept() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    let children: Vec<Child> = (0..60).map(|_| start(&home, &["paste"], JSON.as_bytes())).collect();
    for child in children {
        assert_eq!(child.wait_with_output().unwrap().stdout, SHORT.as_bytes());
    }
    assert_eq!(totals(&home), [60, 60 * JSON.len() as u64, 60 * SHORT.len() as u64]);
    assert!(calls(&home).iter().all(|line| line.len() == 6));
}

#[test]
fn older_lines_are_added_up_and_the_totals_stay_also_with_writers_at_the_same_time() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    let (mut lines, mut count) = (String::new(), 0);
    while lines.len() <= (1 << 20) + 1000 {
        let day = 1_700_000_000 + count % 40 * 86_400;
        lines += &format!("{day}\talpha.f\t100\t60\tshorter\t7\n{day}\talpha.f\t100\t100\tsame\t7\t130\n");
        count += 1;
    }
    home.write("store/ledger.tsv", &lines);
    let children: Vec<Child> = (0..40).map(|_| start(&home, &["paste"], JSON.as_bytes())).collect();
    for child in children {
        assert!(child.wait_with_output().unwrap().status.success());
    }
    let size = || std::fs::metadata(ledger(&home)).unwrap().len();
    let want = [2 * count + 40, 200 * count + 40 * JSON.len() as u64, 160 * count + 40 * SHORT.len() as u64];
    wait_for(|| size() < 1 << 20 && totals(&home) == want, "the older lines are not added up, or one is lost");
    let number = |line: &[String], place: usize| line.get(place).map_or(0, |n| n.parse::<u64>().unwrap());
    let avoided: u64 = calls(&home)
        .iter()
        .map(|line| match line[0].as_str() {
            "day" => number(line, 10),
            _ => number(line, 6).saturating_sub(number(line, 2)),
        })
        .sum();
    assert_eq!(avoided, 30 * count);
    let kept = calls(&home);
    assert!(kept.iter().filter(|line| line[0] == "day").count() >= 40);
    assert!(kept.iter().rev().take(20).all(|line| line[0] != "day"));
}

#[test]
fn a_line_is_kept_also_when_the_lock_is_held_for_long() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    paste(&home, JSON.as_bytes());
    let held = std::fs::File::open(home.path("store/ledger.lock")).unwrap();
    held.lock().unwrap();
    let started = Instant::now();
    assert_eq!(paste(&home, JSON.as_bytes()).stdout, SHORT.as_bytes());
    assert!(started.elapsed() < Duration::from_secs(2), "a held lock holds the call");
    assert_eq!(totals(&home)[0], 2);
}

#[test]
fn a_line_that_is_still_being_written_stays_whole_when_older_lines_are_added_up() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    let mut lines = String::new();
    while lines.len() <= (1 << 20) + 1000 {
        lines += "1700000000\talpha.f\t100\t60\tshorter\t7\n";
    }
    home.write("store/ledger.tsv", &lines);
    home.write("store/page.html", "a page that was written this moment");
    paste(&home, JSON.as_bytes());
    let mut file = std::fs::OpenOptions::new().append(true).open(ledger(&home)).unwrap();
    write!(file, "1700000001\talpha.f\t100\t60\tshorter\t2").unwrap();
    let size = || std::fs::metadata(ledger(&home)).unwrap().len();
    wait_for(|| size() < 1 << 20, "the older lines are not added up");
    let mut file = std::fs::OpenOptions::new().append(true).open(ledger(&home)).unwrap();
    writeln!(file, "5").unwrap();
    let text = std::fs::read_to_string(ledger(&home)).unwrap();
    assert!(text.ends_with("\n1700000001\talpha.f\t100\t60\tshorter\t25\n"), "{:?}", &text[text.len() - 120..]);
}

#[test]
fn a_ledger_that_cannot_be_written_changes_nothing_of_the_call() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    let good = paste(&home, JSON.as_bytes());
    std::fs::rename(ledger(&home), home.path("away")).unwrap();
    std::fs::create_dir(ledger(&home)).unwrap();
    let blocked = paste(&home, JSON.as_bytes());
    assert_eq!((&good.stdout, &good.stderr, good.status), (&blocked.stdout, &blocked.stderr, blocked.status));

    std::fs::remove_dir(ledger(&home)).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(ledger(&home)).status().unwrap().success());
    let started = Instant::now();
    assert_eq!(paste(&home, JSON.as_bytes()).stdout, SHORT.as_bytes());
    assert!(started.elapsed() < Duration::from_secs(2), "a pipe in place of the ledger holds the call");
    std::fs::remove_file(ledger(&home)).unwrap();

    let mode = |bits| std::fs::set_permissions(home.path("store"), std::fs::Permissions::from_mode(bits)).unwrap();
    mode(0o500);
    let locked = paste(&home, JSON.as_bytes());
    mode(0o700);
    assert_eq!((good.stdout, good.stderr, good.status), (locked.stdout, locked.stderr, locked.status));
}

#[test]
fn off_keeps_nothing_and_clear_forgets() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    paste(&home, JSON.as_bytes());
    home.say(&["ledger", "off"]);
    paste(&home, JSON.as_bytes());
    assert_eq!(calls(&home).len(), 1);
    home.say(&["page"]);
    assert!(page(&home).contains("The ledger is off"));
    home.say(&["ledger", "on"]);
    paste(&home, JSON.as_bytes());
    assert_eq!(calls(&home).len(), 2);
    home.say(&["ledger", "clear"]);
    assert!(calls(&home).is_empty());
    assert!(!about_calls(&home).contains("alpha.f"));
}

#[test]
fn the_page_is_written_after_calls_also_for_the_last_of_a_quick_series() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    paste(&home, JSON.as_bytes());
    wait_for(|| page(&home).contains("\"Calls\">1<"), "no page after the first call");
    paste(&home, JSON.as_bytes());
    paste(&home, JSON.as_bytes());
    wait_for(|| page(&home).contains("\"Calls\">3<"), "the last call is missing on the page");
    assert!(!page(&home).contains("<script") && !page(&home).contains("http://") && !page(&home).contains("https://"));
}

#[test]
fn a_clock_that_went_back_loses_no_call_and_does_not_stop_the_page() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    home.write("store/ledger.tsv", format!("{}\talpha.f\t900\t100\tshorter\t7\n", now() + 10 * 86_400));
    let old = home.write("store/page.html", "old");
    let ahead = std::time::SystemTime::now() + Duration::from_secs(3600);
    std::fs::File::options().write(true).open(old).unwrap().set_modified(ahead).unwrap();
    paste(&home, JSON.as_bytes());
    wait_for(|| page(&home).contains("\"Calls\">2<"), "a page with a time in the future stays");
    let all = JSON.len() - SHORT.len() + 800;
    assert!(page(&home).contains(&format!("{all} bytes in all")), "{}", page(&home));
}

#[test]
fn names_on_the_page_are_escaped_and_losses_stand_out() {
    let home = Home::new();
    let at = now();
    let mut lines = format!("{at}\t<img src=x>\"&\t100\t150\tshorter\t7\n");
    for _ in 0..3 {
        lines += &format!("{at}\tbroken.f\t100\t100\tfailed\t7\n");
    }
    lines += &format!("{at}\tmapper\t-\t-\tgiven\t-\nnot a line\n");
    home.write("store/ledger.tsv", lines);
    home.say(&["page"]);
    let page = page(&home);
    assert!(!page.contains("<img") && page.contains("&lt;img src=x&gt;&quot;&amp;"), "{page}");
    assert!(page.contains("50% longer") && page.contains("fails often") && page.contains("not measured here"));
    assert!(page.contains("-50 bytes in all"), "{page}");
}

#[test]
fn page_says_where_it_is_when_nothing_can_open_it() {
    let home = Home::new();
    let said = home.say(&["page"]);
    assert!(said.contains(text(&home.path("store/page.html"))), "{said}");
    assert!(page(&home).contains("Nothing was counted yet"));
}

/// The folder that the program uses, told by where `off` leaves its mark.
fn used(home: &Home, more: &[(&str, &str)]) -> Vec<&'static str> {
    let mut command = home.start(PROGRAM);
    command.env_remove("SETSUZOKU_HOME").envs(more.iter().copied()).arg("off");
    assert!(command.output().unwrap().status.success());
    let all = ["home/.setsuzoku", "home/.local/share/setsuzoku", "data/setsuzoku", "own"];
    all.into_iter().filter(|folder| home.path(folder).join("off").exists()).collect()
}

#[test]
fn a_new_install_uses_the_folder_in_home() {
    let home = Home::new();
    assert_eq!(used(&home, &[]), ["home/.setsuzoku"]);
    let home = Home::new();
    let data = home.path("data");
    assert_eq!(used(&home, &[("XDG_DATA_HOME", text(&data))]), ["home/.setsuzoku"]);
}

#[test]
fn a_folder_of_before_is_still_used_and_a_variable_wins() {
    let home = Home::new();
    home.write("home/.local/share/setsuzoku/log", "");
    assert_eq!(used(&home, &[]), ["home/.local/share/setsuzoku"]);
    assert!(!home.path("home/.setsuzoku").exists());

    let home = Home::new();
    home.write("data/setsuzoku/log", "");
    let data = home.path("data");
    assert_eq!(used(&home, &[("XDG_DATA_HOME", text(&data))]), ["data/setsuzoku"]);

    let home = Home::new();
    home.write("home/.local/share/setsuzoku/log", "");
    let own = home.path("own");
    assert_eq!(used(&home, &[("SETSUZOKU_HOME", text(&own))]), ["own"]);
}

#[test]
fn the_page_shows_each_way_with_its_state_and_the_command_that_changes_it() {
    let home = Home::with(&tool("alpha", "tr -d ' \\n'", PASTE));
    home.say(&["page"]);
    let on = page(&home);
    assert!(on.contains("id=\"on\"") && on.contains("setsuzoku switch alpha.f auto"), "{on}");
    home.say(&["switch", "alpha.f", "off"]);
    home.say(&["page"]);
    let off = page(&home);
    assert!(!off.contains("id=\"on\"") && off.contains("id=\"off\""), "{off}");
    home.say(&["off"]);
    home.say(&["page"]);
    assert!(page(&home).contains("Everything is off now"));
}
