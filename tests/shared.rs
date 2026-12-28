//! The tests that every program of this project has to pass. `spec/README.md` holds the rules.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn program() -> PathBuf {
    std::env::var_os("OTHER_PROGRAM")
        .map_or(env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))).into(), PathBuf::from)
}

fn spec(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("spec").join(name)
}

fn decide(plan: &Path, words: &[&str]) -> String {
    let done = Command::new(program()).arg("decide").arg(plan).arg("--").args(words).output().unwrap();
    assert_eq!(done.status.code(), Some(0));
    assert!(done.stderr.is_empty());
    String::from_utf8(done.stdout).unwrap()
}

fn copy(input: &[u8]) -> Output {
    let mut child = Command::new(program()).arg("copy").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut pipe = child.stdin.take().unwrap();
    std::thread::scope(|s| {
        s.spawn(move || pipe.write_all(input).unwrap());
        child.wait_with_output().unwrap()
    })
}

#[test]
fn decides_like_the_list() {
    let list = std::fs::read_to_string(spec("decisions.tsv")).unwrap();
    for line in list.lines() {
        let words: Vec<&str> = line.split('\t').collect();
        assert_eq!(decide(&spec("plans/good.plan"), &words[1..]), format!("{}\n", words[0]), "{line}");
    }
}

#[test]
fn chooses_nothing_from_a_broken_plan() {
    let good = std::fs::read_to_string(spec("plans/good.plan")).unwrap();
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ats-shared-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let change = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        good.replacen(from, to, 1)
    };
    let mut broken = vec![
        String::new(),
        "\n".into(),
        good.trim_end().into(),
        format!("{good}\n"),
        format!("{good}end\t6\n"),
        good.replace('\n', "\r\n"),
        change("plan\t1", "plan\t2"),
        change("table\tinvented\n", ""),
        change("table\tinvented", "table\t"),
        change("table\tinvented", "table\ta\tb"),
        change("end\t6", "end\t5"),
        change("end\t6", "end\t+6"),
        change("end\t6\n", ""),
        change("instead\t1000", "always\t1000"),
        change("instead\t1000", "instead\t-1"),
        change("instead\t1000", "instead\t"),
        change("instead\t1000", "instead\t11111111111111111111"),
        change("function\ta.log", "function\t"),
        change("command\tgit\tlog\n", ""),
        change("command\tgit\tlog", "command"),
        change("command\tgit\tlog", "command\tgit\t"),
        change("command\tgit\tlog", "command\tgit\tlog\ncommand\tgit\tlog"),
        change("exits\t0\n", ""),
        change("exits\t0", "exits\t256"),
        change("exits\t0", "exits\t0\noutput\tjson\t1\t2"),
        change("output\tjson\t10\t100\n", ""),
        change("output\tjson", "output\txml"),
        change("file\t/bin/sh\t1\t2\t3\t4\n", ""),
        change("file\t/bin/sh", "file\tbin/sh"),
        change("file\t/bin/sh\t1", "file\t/bin/sh"),
        change("env\tKEY", "env\t"),
        change("env\tKEY", "env\tA=B"),
        change("call\t/a/tool\t{command}\n", ""),
        change("flags\t", "colour\t"),
        change("session\t1000", "session\t1000\ncommand\tx"),
        change("session\t1000", "session\t1000\ntext\t/bin/sh"),
        change("session\t1000", "session\t1000\nwithout\tWorkflow"),
        change("session\t1000", "start\t1000"),
        change("session\t1000", "line\t1000"),
        change("session\t1000", "line\t1000\noutput\ttext\t1\t2\nback\tbytes\t/b/tool"),
        good.replace("filter\t1000\ncommand\tcat", "line\t1000\nback\tjson\t/a/tool\ncommand\tcat"),
        change("session\t1000", "start\t1000\nwithout\tWorkflow"),
        change("session\t1000", "session\t1000\nback\tbytes\t/b/tool"),
        change("call\t/a/tool\t{command}", "text\t/bin/sh"),
        change("call\t/a/tool\t{command}", "call\t/a/tool\t{command}\nback\tbytes\t/a/tool"),
        change("output\tjson\t10\t100", "output\tjson\t10\t100\nback\tjson"),
        change("output\tjson\t10\t100", "output\tjson\t10\t100\nback\t/a/tool"),
        change("output\tjson\t10\t100", "output\ttext\t10\t100\nback\tjson\t/a/tool"),
        change("output\tjson\t10\t100", "output\tjson\t10\t100\nback\tjson\t/a/tool\nback\tjson\t/a/tool"),
        good.replace("call\t/b/tool\nfunction", "text\t/bin/other\nfunction"),
        good.replace("call\t/b/tool\nfunction", "text\t/bin/sh\nenv\tA\tb\nfunction"),
        good.replace("call\t/b/tool\nfunction", "text\t/bin/sh\ntext\t/bin/sh\nfunction"),
    ];
    let lines: Vec<&str> = good.lines().collect();
    broken.extend((0..lines.len()).map(|n| lines[..n].join("\n") + "\n"));
    for (number, text) in broken.iter().enumerate() {
        let plan = folder.join(number.to_string());
        std::fs::write(&plan, text).unwrap();
        assert_eq!(decide(&plan, &["cat", "x.json"]), "pass through\n", "{number}: {text}");
        assert_eq!(decide(&plan, &["git", "log"]), "pass through\n", "{number}: {text}");
    }
    assert_eq!(decide(&folder.join("missing"), &["git", "log"]), "pass through\n");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn copies_every_byte() {
    let all: Vec<u8> = (0..=255).collect();
    let mut state = 1u32;
    let noise: Vec<u8> = std::iter::repeat_with(|| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    })
    .take(5_000_001)
    .collect();
    for input in [&b""[..], b"\0", b"no new line", &all, &noise[..65_535], &noise[..65_536], &noise[..65_537], &noise] {
        let done = copy(input);
        assert_eq!(done.status.code(), Some(0));
        assert!(done.stdout == input, "{} bytes came back as {}", input.len(), done.stdout.len());
    }
}
