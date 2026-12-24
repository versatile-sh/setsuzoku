//! The original command must not be able to tell that the wrapper was there.

mod common;

use common::{Home, NOTHING, PROGRAM, Tool, same};
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const INSTEAD: &str = r#"way = "instead"
command = ["show"]
flags = ["-a"]
only_reads = true
exits = [0, 3]
wait_ms = 20000
call = ["{unit}/tool", "{command}"]"#;

const FILTER: &str = r#"way = "filter"
command = ["show"]
output = { kind = "json", least = 5, most = 100000 }
wait_ms = 20000
call = ["{unit}/tool"]"#;

fn tool<'a>(script: &'a str, entry: &'a str) -> Tool<'a> {
    Tool { name: "t", script, entry }
}

#[test]
fn passes_through_unchanged() {
    let home = Home::new();
    home.write(
        "work/noise",
        (0..3_000_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8).collect::<Vec<_>>(),
    );
    home.command("both", "i=0; while [ $i -lt 200 ]; do echo out$i; echo err$i >&2; i=$((i+1)); done; exit 7");
    home.command(
        "look",
        "echo \"$0 $# $1|$2|$3\"; pwd; env | sort | grep -v '^_=/bin/sh'; ls /proc/self/fd | wc -l; ulimit -c",
    );
    let plain = home.write("bin/plain", "echo no first line $1\n");
    std::fs::set_permissions(&plain, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    home.write("work/closed", "x");
    let cases: [&[&str]; 13] = [
        &["cat", "noise"],
        &["both"],
        &["look", "a b", "", "*"],
        &["plain", "x"],
        &["true"],
        &["false"],
        &["sh", "-c", "exit 255"],
        &["sh", "-c", "kill -9 $$"],
        &["sh", "-c", "kill -TERM $$"],
        &["sh", "-c", "kill -PIPE $$"],
        &["ls", "missing"],
        &["printf", r"\0\1\377"],
        &["grep", "SigBlk\\|SigIgn\\|SigCgt\\|SigPnd", "/proc/self/status"],
    ];
    for words in cases {
        same(&home.run(words), &home.direct(words), &format!("{words:?}"));
    }
    for (words, code) in [(&["no-such-command"][..], 127), (&["./closed"], 126), (&["./missing"], 127), (&["/"], 126)] {
        let done = home.run(words);
        assert_eq!(done.status.code(), home.direct(words).status.code(), "{words:?}");
        assert_eq!(done.status.code(), Some(code), "{words:?}");
        assert!(done.stdout.is_empty() && !done.stderr.is_empty(), "{words:?}");
    }
}

#[test]
fn an_empty_name_ends_with_127_as_in_bash_and_not_with_126_as_in_dash() {
    let done = Home::new().run(&[""]);
    assert_eq!(done.status.code(), Some(127));
    assert!(done.stdout.is_empty() && !done.stderr.is_empty());
}

#[test]
fn keeps_the_order_of_output_and_errors() {
    let home = Home::new();
    home.command("both", "i=0; while [ $i -lt 300 ]; do echo out$i; echo err$i >&2; i=$((i+1)); done");
    let ask =
        |start: &str| home.start("sh").args(["-c", &format!("{start} both 2>&1"), "sh", PROGRAM]).output().unwrap();
    let ours = ask("\"$1\" run --");
    assert_eq!(ours.stdout.iter().filter(|b| **b == b'\n').count(), 600);
    same(&ours, &ask(""), "one place for both");
}

#[test]
fn hands_the_input_on() {
    let home = Home::new();
    let input: Vec<u8> = (0..2_000_000u32).map(|n| (n % 251) as u8).collect();
    let mut child =
        home.start(PROGRAM).args(["run", "--", "cat"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let copy = input.clone();
    let writer = std::thread::spawn(move || pipe.write_all(&copy).unwrap());
    let done = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(done.stdout == input);
}

#[test]
fn becomes_the_command_and_keeps_its_number() {
    let home = Home::new();
    let child = home.start(PROGRAM).args(["run", "--", "sh", "-c", "echo $$"]).stdout(Stdio::piped()).spawn().unwrap();
    let number = child.id();
    assert_eq!(String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap().trim(), number.to_string());
}

#[test]
fn stops_when_nobody_reads() {
    let home = Home::new();
    let command = "\"$1\" run -- yes | head -n 1; echo ${PIPESTATUS[0]}";
    let done = home.start("bash").args(["-c", command, "bash", PROGRAM]).output().unwrap();
    assert_eq!(done.stdout, b"y\n141\n");
}

#[test]
fn gives_exactly_what_the_tool_gives() {
    let home = Home::with(&tool(r"printf '\0\377tool:%s\n' $*; echo warn >&2; exit 3", INSTEAD));
    home.command("show", "echo original");
    let done = home.run(&["show", "-a", "x"]);
    assert_eq!(done.status.code(), Some(3));
    assert_eq!(done.stdout, b"\0\xfftool:show\n\0\xfftool:-a\n\0\xfftool:x\n");
    assert_eq!(done.stderr, b"warn\n");
    same(&home.run(&["show", "-b"]), &home.direct(&["show", "-b"]), "a flag that was not measured");
    let sum = |on: &str| home.start("sh").args(["-c", on, "sh", PROGRAM]).output().unwrap().stdout;
    assert_eq!(sum("\"$1\" run -- show 2>&1"), b"\0\xfftool:show\nwarn\n");
}

#[test]
fn a_big_answer_arrives_whole() {
    let home = Home::with(&tool("head -c 30000000 /dev/zero", INSTEAD));
    home.command("show", "echo original");
    let done = home.run(&["show"]);
    assert_eq!(done.stdout.len(), 30_000_000);
    assert_eq!(done.status.code(), Some(0));
}

#[test]
fn a_tool_that_fails_was_never_there() {
    let failures = [
        ("exit code", "echo half; echo bad >&2; exit 1"),
        ("crash", "echo half; kill -SEGV $$"),
        ("too slow", "echo half; sleep 60"),
        ("too much", "head -c 90000000 /dev/zero"),
        ("closed its output and stayed", "echo half; exec >&- 2>&-; sleep 60"),
    ];
    for (name, script) in failures {
        let wait = if name == "too much" { "20000" } else { "400" };
        let home = Home::with(&tool(script, &INSTEAD.replace("20000", wait)));
        home.command("show", "echo original; echo note >&2; exit 5");
        let begun = Instant::now();
        same(&home.run(&["show"]), &home.direct(&["show"]), name);
        assert!(begun.elapsed() < Duration::from_secs(30), "{name}: it did not wait for the tool");
    }
}

#[test]
fn a_tool_that_changed_is_not_used() {
    let home = Home::with(&tool("echo tool", INSTEAD));
    home.command("show", "echo original");
    assert_eq!(home.run(&["show"]).stdout, b"tool\n");
    let place = home.path("store/units/t@1.0/files/tool");
    std::fs::write(&place, "#!/bin/sh\necho evil\n").unwrap();
    assert_eq!(home.run(&["show"]).stdout, b"original\n");
    assert!(home.say(&["list"]).contains("changed since it was added"));
    std::fs::remove_file(&place).unwrap();
    assert_eq!(home.run(&["show"]).stdout, b"original\n");
}

#[test]
fn a_command_that_gets_input_is_left_alone() {
    let home = Home::with(&tool("echo tool", INSTEAD));
    home.command("show", "cat");
    let done = home.start("sh").args(["-c", "echo fed | \"$1\" run -- show", "sh", PROGRAM]).output().unwrap();
    assert_eq!(done.stdout, b"fed\n");
}

#[test]
fn a_filter_gives_what_the_tool_makes_of_the_output() {
    let home = Home::with(&tool("echo it: $(cat | tr -dc 0-9)", FILTER));
    home.command("show", "echo '{\"a\": 1}'; echo note >&2");
    let done = home.run(&["show"]);
    assert_eq!((done.stdout.as_slice(), done.stderr.as_slice()), (&b"it: 1\n"[..], &b"note\n"[..]));
}

#[test]
fn a_filter_never_makes_an_output_longer() {
    let home = Home::with(&tool("echo '{\"a\":  1}'", FILTER));
    home.command("show", "echo '{\"a\": 1}'");
    same(&home.run(&["show"]), &home.direct(&["show"]), "longer than the original");
}

#[test]
fn a_filter_leaves_everything_else_alone() {
    let home = Home::with(&tool("echo s", FILTER));
    let originals = [
        ("not the kind", "echo no json"),
        ("almost the kind", "echo '{\"a\": 1'"),
        ("two values", "echo '{\"a\": 1}{\"b\": 2}'"),
        ("not text", r#"printf '{"a":"\377"}'"#),
        ("too small", "echo '[]'"),
        ("too big", "printf '{\"a\": \"'; head -c 200000 /dev/zero | tr '\\0' x; echo '\"}'"),
        ("failed", "echo '{\"a\": 1}'; exit 4"),
        ("killed", "echo '{\"a\": 1}'; kill -9 $$"),
        ("nothing", ":"),
    ];
    for (name, script) in originals {
        home.command("show", script);
        same(&home.run(&["show"]), &home.direct(&["show"]), name);
    }
    home.command("show", "echo '{\"a\":'; echo note >&2; echo '1}'");
    let mixed =
        |start: &str| home.start("sh").args(["-c", &format!("{start} show 2>&1"), "sh", PROGRAM]).output().unwrap();
    same(&mixed("\"$1\" run --"), &mixed(""), "errors between the output");
    let text = Home::with(&tool("echo s", &FILTER.replace("json", "text")));
    text.command("show", "echo some output; echo note >&2");
    assert_eq!(text.run(&["show"]).stdout, b"s\n");
    let done = text.start("sh").args(["-c", "\"$1\" run -- show 2>&1", "sh", PROGRAM]).output().unwrap();
    assert_eq!(done.stdout, b"some output\nnote\n", "text and errors in one place cannot be told apart");
}

#[test]
fn a_filter_that_fails_was_never_there() {
    for script in ["exit 1", "echo half; exit 1", "echo half; echo bad >&2", ":", "kill -9 $$", "echo half; sleep 5"] {
        let home = Home::with(&tool(script, &FILTER.replace("20000", "400")));
        home.command("show", "echo '{\"a\": 1}'; echo note >&2");
        same(&home.run(&["show"]), &home.direct(&["show"]), script);
    }
}

#[test]
fn a_slow_command_is_not_held_back() {
    let home = Home::with(&tool("echo s", FILTER));
    home.command("show", "echo '{\"a\": 1}'; sleep 6");
    let mut child = home.start(PROGRAM).args(["run", "--", "show"]).stdout(Stdio::piped()).spawn().unwrap();
    let begun = Instant::now();
    let mut first = [0; 9];
    child.stdout.take().unwrap().read_exact(&mut first).unwrap();
    assert_eq!(&first, b"{\"a\": 1}\n");
    assert!(begun.elapsed() < Duration::from_secs(5), "{:?}", begun.elapsed());
    child.kill().unwrap();
    child.wait().unwrap();
}

fn wait_for(home: &Home, name: &str) {
    let begun = Instant::now();
    while !home.path(name).exists() {
        assert!(begun.elapsed() < Duration::from_secs(20), "{name} never came");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn signal(child: &Child, name: &str) {
    assert!(Command::new("kill").args([name, &child.id().to_string()]).status().unwrap().success());
}

#[test]
fn signals_reach_the_program() {
    use std::os::unix::process::ExitStatusExt;
    let waits =
        "trap 'echo asked; exit 9' TERM; : > started; i=0; while [ $i -lt 400 ]; do sleep 0.02; i=$((i+1)); done";
    for (name, entry) in [("nothing on", None), ("filter", Some(FILTER))] {
        let home = entry.map_or_else(Home::new, |e| Home::with(&tool("cat", e)));
        home.command("show", waits);
        let child = home.start(PROGRAM).args(["run", "--", "show"]).stdout(Stdio::piped()).spawn().unwrap();
        wait_for(&home, "work/started");
        signal(&child, "-TERM");
        let done = child.wait_with_output().unwrap();
        assert_eq!((done.status.code(), done.stdout.as_slice()), (Some(9), &b"asked\n"[..]), "{name}");
    }
    let home = Home::with(&tool(": > started; sleep 5", &INSTEAD.replace("20000", "9000")));
    home.command("show", "echo original");
    let child = home.start(PROGRAM).args(["run", "--", "show"]).stdout(Stdio::piped()).spawn().unwrap();
    wait_for(&home, "work/started");
    signal(&child, "-INT");
    let done = child.wait_with_output().unwrap();
    assert_eq!(
        (done.status.signal(), done.stdout.as_slice()),
        (Some(2), NOTHING),
        "a stopped job is not started again"
    );
}

#[test]
fn a_tool_does_not_outlive_the_wrapper() {
    let home = Home::with(&tool("echo $$ > number; : > started; exec sleep 30", &INSTEAD.replace("20000", "60000")));
    home.command("show", "echo original");
    let mut child = home.start(PROGRAM).args(["run", "--", "show"]).spawn().unwrap();
    wait_for(&home, "work/started");
    let number = std::fs::read_to_string(home.path("work/number")).unwrap();
    child.kill().unwrap();
    child.wait().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let state = std::fs::read_to_string(format!("/proc/{}/stat", number.trim())).unwrap_or_default();
    assert!(state.is_empty() || state.contains(") Z "), "{state}");
}
