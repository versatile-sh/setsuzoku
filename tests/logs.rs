//! A log that is handed over: only a log gets shorter, and only when every byte comes back.

mod common;

use common::{Home, NAME, PROGRAM, Tool, text};
use std::fmt::Write as _;
use std::process::Output;

const ENTRY: &str = "way = \"paste\"\noutput = { kind = \"log\", least = 1, most = 90000 }\ncall = [\"{unit}/tool\"]\n\
                     back = [\"{unit}/tool\", \"back\"]";
/// Keeps a copy and says one word; with `back` it gives the copy again.
const KEEPS: &str = "if [ \"$1\" = back ]; then cat \"$0.kept\"; else tee \"$0.kept\" > /dev/null; echo short; fi";
/// The same, but the white space at the end is gone when it comes back.
const TRIMS: &str =
    "if [ \"$1\" = back ]; then printf %s \"$(cat \"$0.kept\")\"; else tee \"$0.kept\" > /dev/null; echo short; fi";

fn lines(count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).fold(String::new(), |mut all, at| {
        let _ = writeln!(all, "{}", line(at));
        all
    })
}

fn paste(home: &Home, words: &[&str], given: &[u8]) -> Output {
    let place = home.path("work/given");
    std::fs::write(&place, given).unwrap();
    home.start(PROGRAM).arg("paste").args(words).stdin(std::fs::File::open(place).unwrap()).output().unwrap()
}

fn stays(home: &Home, words: &[&str], what: &str, given: &[u8]) {
    let done = paste(home, words, given);
    assert!(done.stdout == given, "{what}: every byte has to stay");
    let line = String::from_utf8(done.stderr).unwrap();
    assert!(line.starts_with(&format!("{NAME}: unchanged: ")), "{what}: {line}");
}

fn logs() -> Vec<(&'static str, String)> {
    let at = |at: usize| format!("{:02}:{:02}", at / 60, at % 60);
    vec![
        ("a server", lines(9, |n| format!("2026-01-02T03:{}.123Z INFO request {n} done", at(n)))),
        ("a server in a container", lines(9, |n| format!("web-1  | 2026/01/02 03:{} [notice] 7#7: worker {n}", at(n)))),
        ("syslog", lines(9, |n| format!("Jan  2 03:{} host sshd[{n}]: Accepted key for root", at(n)))),
        ("the short clock", lines(9, |n| format!("I0102 03:{}.000123       1 server.go:{n}] ready", at(n)))),
        ("fields", lines(9, |n| format!("time=\"2026-01-02T03:{}Z\" level=info msg=\"step {n}\"", at(n)))),
        ("JSON lines", lines(9, |n| format!("{{\"ts\":\"2026-01-02T03:{}Z\",\"msg\":\"step {n}\"}}", at(n)))),
        ("access", lines(9, |n| format!("10.0.0.{n} - - [02/Jan/2026:03:{} +0000] \"GET / HTTP/1.1\" 200 5", at(n)))),
        ("columns", lines(9, |n| format!("2026-01-02T03:{}.123Z\tinfo\tapp/main.go:{n}\tready", at(n)))),
        (
            "a trace",
            lines(9, |n| format!("2026-01-02 03:{} ERROR failed\n  at Main.run(Main.java:{n})", at(n)))
                + &lines(9, |n| format!("2026-01-02 04:{} INFO again", at(n))),
        ),
    ]
}

fn others() -> Vec<(&'static str, String)> {
    let day = |n: usize| format!("2026-01-02 03:04:{n:02}");
    let log = lines(9, |n| format!("{} INFO request {n}", day(n)));
    let numbered = lines(20, |n| format!("{} an entry", day(n)));
    vec![
        ("JSON", format!("[{}\"end\"]", lines(9, |n| format!("\"{} INFO request {n}\",", day(n))))),
        ("JSON with the time as a value", lines(9, |n| format!("{{\"id\":{n},\"born\":\"{}\"}}", day(n)))),
        (
            "a JSON list with one line for each time",
            format!("[\n{}{{}}]", lines(9, |n| format!("{{\"ts\":\"{}\"}},", day(n)))),
        ),
        ("a page", format!("<!doctype html><html><body><pre>\n{log}</pre></body></html>")),
        ("a page that starts with a comment", format!("<!-- a run -->\n<pre>\n{log}</pre>")),
        ("a piece of a page", lines(9, |n| format!("<li>{} INFO request {n}</li>", day(n)))),
        ("code", lines(9, |n| format!("    let at_{n} = parse(\"{}\");", day(n)))),
        ("code that calls with times", lines(9, |n| format!("wait(12:30:{n:02});"))),
        ("a comment", lines(9, |n| format!("// {} was request {n}", day(n)))),
        ("a table in Markdown", lines(9, |n| format!("| {} | request {n} |", day(n)))),
        ("a table with commas", format!("at,what\n{}", lines(9, |n| format!("{},request {n}", day(n))))),
        ("a table with commas and no names", lines(9, |n| format!("{},request {n},done", day(n)))),
        ("a table with semicolons", format!("at;what\n{}", lines(9, |n| format!("{};request {n}", day(n))))),
        ("a table with tabs", format!("at\twhat\n{}", lines(9, |n| format!("{}\trequest {n}", day(n))))),
        ("SQL", lines(9, |n| format!("({n}, '{}', 'request'),", day(n)))),
        ("a list of files", lines(9, |n| format!("-rw-r--r-- 1 a a {n} {}.000000000 +0000 file-{n}", day(n)))),
        (
            "a history",
            lines(9, |n| {
                format!("{} {} change {n}", ["ab", "cd", "ef", "fa", "bb", "cc", "dd", "ee", "ff"][n], day(n))
            }),
        ),
        (
            "a diff",
            format!(
                "diff --git a/run.log b/run.log\n--- a/run.log\n+++ b/run.log\n@@ -1,20 +1,20 @@\n{}",
                lines(20, |n| format!(" {} INFO", day(n)))
            ),
        ),
        ("a piece of a diff", format!("@@ -1,20 +1,20 @@\n{numbered}")),
        ("added lines", lines(9, |n| format!("+{} INFO request {n}", day(n)))),
        ("subtitles", lines(9, |n| format!("{n}\n00:00:{n:02},000 --> 00:00:{:02},500\nA word\n", n + 1))),
        (
            "prose",
            lines(9, |n| {
                format!(
                    "The train of {} was late, and nobody knew why it stood still {n} times.",
                    ["one", "two", "ten"][n % 3]
                )
            }),
        ),
        (
            "prose that names times",
            lines(9, |n| {
                format!(
                    "{} came at 12:30:{n:02}, and then we went home.",
                    ["Ann", "Bob", "Cid", "Dan", "Eve", "Fay", "Gus", "Hal", "Ida"][n]
                )
            }),
        ),
        ("addresses", lines(9, |n| format!("aa:bb:cc:00:11:{n:02} is host {n}, 12:34:56:78:90:{n:02}"))),
        ("four lines of a log", lines(4, |n| format!("{} INFO request {n}", day(n)))),
        ("a log with few times", lines(9, |n| format!("{} ERROR\n  at a\n  at b\n  at c", day(n)))),
        ("nothing", String::new()),
    ]
}

#[test]
fn a_log_is_seen_by_itself_and_comes_back_byte_for_byte() {
    let home = Home::with(&Tool { name: "folds", script: KEEPS, entry: ENTRY });
    for (what, log) in logs() {
        for log in [log.clone(), log.replace('\n', "\r\n"), log.trim_end().to_string(), log + "\n \n\n"] {
            let done = paste(&home, &[], log.as_bytes());
            let line = String::from_utf8_lossy(&done.stderr);
            assert_eq!(done.stdout, b"short\n", "{what}: {line}");
            assert!(line.contains("a log, by folds.f: ") && line.contains("nothing of the text is lost"), "{line}");
        }
    }
}

#[test]
fn a_text_that_is_no_log_stays_as_it_is() {
    let home = Home::with(&Tool { name: "folds", script: KEEPS, entry: ENTRY });
    for (what, other) in others() {
        stays(&home, &[], what, other.as_bytes());
        stays(&home, &["--as", "log"], what, other.as_bytes());
        stays(&home, &[text(&home.write("work/run.log", &other))], what, other.as_bytes());
    }
}

#[test]
fn a_log_with_a_broken_letter_or_a_zero_byte_stays_as_it_is() {
    let home = Home::with(&Tool { name: "folds", script: KEEPS, entry: ENTRY });
    for (what, log) in logs() {
        for broken in [&b"\xff\xfe"[..], b"\0", b"\xc3"] {
            let given = [log.as_bytes(), broken].concat();
            stays(&home, &[], what, &given);
            stays(&home, &["--as", "log"], what, &given);
        }
    }
}

#[test]
fn a_log_stays_when_one_byte_at_its_end_would_not_come_back() {
    let home = Home::with(&Tool { name: "folds", script: TRIMS, entry: ENTRY });
    let log = &logs()[0].1;
    stays(&home, &[], "the last line break is gone", log.as_bytes());
    assert_eq!(paste(&home, &[], log.trim_end().as_bytes()).stdout, b"short\n");
}

#[test]
fn at_most_one_form_takes_a_text() {
    let home = Home::new();
    let kinds = ["html", "json", "log"];
    for kind in kinds {
        let script = format!("echo {kind}");
        let entry = ENTRY.replace("\"log\"", &format!("\"{kind}\"")).replace("back = [\"{unit}/tool\", \"back\"]", "");
        let entry = if kind == "log" { ENTRY.to_string() } else { entry };
        let script = if kind == "log" { KEEPS.replace("echo short", "echo log") } else { script };
        home.install(&Tool { name: kind, script: &script, entry: &entry }, "1.0");
        home.say(&["switch", &format!("{kind}.f"), "on"]);
    }
    for (what, given) in logs().into_iter().chain(others()) {
        let by_itself = paste(&home, &[], given.as_bytes()).stdout;
        let takes: Vec<&str> = kinds
            .into_iter()
            .filter(|kind| paste(&home, &["--as", kind], given.as_bytes()).stdout == format!("{kind}\n").as_bytes())
            .collect();
        assert!(takes.len() <= 1, "{what}: {takes:?}");
        let expected = takes.first().map_or(given.clone().into_bytes(), |kind| format!("{kind}\n").into_bytes());
        assert_eq!(by_itself, expected, "{what}");
    }
}
