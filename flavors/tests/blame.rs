use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_blame"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let mut to = child.stdin.take().expect("a pipe");
    let input = input.to_vec();
    let writer = std::thread::spawn(move || to.write_all(&input));
    let done = child.wait_with_output().expect("the program ends");
    writer.join().expect("no panic").ok();
    done
}

/// The shorter text, after the way back made the same bytes again, or nothing when the input came out as it was.
fn short(input: &str) -> Option<String> {
    let done = run(&[], input.as_bytes());
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() && !said.contains("internal"), "{said}: {input:?}");
    if !said.is_empty() {
        assert!(said.starts_with("blame: input unchanged: "), "{said}");
        assert!(done.stdout == input.as_bytes(), "{input:?}");
        return None;
    }
    let back = run(&["--back"], &done.stdout);
    let text = String::from_utf8(done.stdout).expect("text");
    assert!(back.stdout == input.as_bytes() && back.stderr.is_empty(), "{input:?}\n{text}");
    assert!(text.len() < input.len(), "{input:?}\n{text}");
    Some(text)
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.roll(from.len())]
    }
}

struct Said {
    commit: String,
    author: &'static str,
    time: &'static str,
    number: String,
    text: &'static str,
}

const AUTHORS: [&str; 6] = ["Ada Lovelace", "Bo", "some[bot]", "Ada", "Not Committed (Yet) B", "\u{e9} \u{fc}"];
const ODD: [&str; 6] = ["", "Ada (x) y", "Ada  B", "2024-01-01", "a (b", " x"];
const TIMES: [&str; 3] = ["2026-12-24 10:12:33 +0100", "2023-01-02 00:00:00 -0300", "2023-01-02 00:00:01 -0300"];
const TEXTS: [&str; 9] =
    ["", "    let a = 1;", "7:x", ") (", "abcdef01", "\tif x {", "  ", "^0a1b2c3 (Ada 2023-01-02)", "\u{e9}: \u{2014}"];

/// What git prints for some lines: the numbers and authors stand in columns, and a commit always says the same.
fn blamed(dice: &mut Dice, odd: usize) -> (String, Vec<Said>) {
    let commits: Vec<(String, &str, &str, &str)> = (0..dice.roll(5) + 1)
        .map(|n| {
            let author = if dice.roll(100) < odd { ODD[dice.roll(6)] } else { AUTHORS[dice.roll(6)] };
            let commit = format!("{}{n}{}", dice.pick(&["^0a1b2", "00000", "abcde", "12345"]), dice.pick(&["f", "ff"]));
            (commit, dice.pick(&["", "", "", "old/name.rs", "n.rs"]), author, TIMES[dice.roll(3)])
        })
        .collect();
    let path = commits.iter().map(|c| c.1.len()).max().unwrap_or(0);
    let author = commits.iter().map(|c| c.2.chars().count()).max().unwrap_or(0);
    let begin = [1, 95][dice.roll(2)];
    let count = dice.roll(20) + 1;
    let wide = (begin + count - 1).to_string().len();
    let mut text = String::new();
    let mut said = Vec::new();
    for number in begin..begin + count {
        let (commit, old, who, time) = &commits[dice.roll(commits.len())];
        let old = if path == 0 { String::new() } else { format!("{old:<path$} ") };
        let line = TEXTS[dice.roll(TEXTS.len())];
        text.push_str(&format!("{commit} {old}({who:<author$} {time} {number:>wide$}) {line}\n"));
        said.push(Said { commit: commit.clone(), author: who, time, number: number.to_string(), text: line });
    }
    (text, said)
}

#[test]
fn a_commit_stands_once_above_its_lines() {
    let input = "^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100  9) use a;\n\
                 abcdef01 (Bo           2023-01-02 00:00:00 -0300 10) \n\
                 ^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100 11)     b: 1,\n\
                 ^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100 12) }\n";
    let wanted = "^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100)\n9:use a;\n\
                  abcdef01 (Bo 2023-01-02 00:00:00 -0300)\n10:\n^0a1b2c3\n11:    b: 1,\n12:}\n";
    assert_eq!(short(input).as_deref(), Some(wanted));
}

#[test]
fn a_file_that_had_another_name_keeps_it() {
    let input = "12345678 old/a.rs (Ada 2023-01-02 00:00:00 -0300 1) a\n\
                 12345678 old/a.rs (Ada 2023-01-02 00:00:00 -0300 2) b\n\
                 abcdef01 a.rs     (Bo  2023-01-02 00:00:01 -0300 3) c\n\
                 12345678 b.rs     (Ada 2023-01-02 00:00:00 -0300 4) d\n";
    let wanted = "12345678 old/a.rs (Ada 2023-01-02 00:00:00 -0300)\n1:a\n2:b\n\
                  abcdef01 a.rs (Bo 2023-01-02 00:00:01 -0300)\n3:c\n\
                  12345678 b.rs (Ada 2023-01-02 00:00:00 -0300)\n4:d\n";
    assert_eq!(short(input).as_deref(), Some(wanted));
}

#[test]
fn names_of_every_width_come_back() {
    let input = "12345678 (\u{738b}\u{5c0f}\u{660e}       2023-01-02 00:00:00 -0300 1) a\n\
                 12345678 (\u{738b}\u{5c0f}\u{660e}       2023-01-02 00:00:00 -0300 2) b\n\
                 abcdef01 (Ada (x.y) B  2023-01-02 00:00:01 -0300 3) c\n\
                 abcdef02 (Zoe\u{308} Lovelace 2023-01-02 00:00:01 -0300 4) d\n";
    assert!(short(input).is_some());
}

#[test]
fn what_is_no_blame_stays_as_it_is() {
    let line = "abcdef01 (Bo 2023-01-02 00:00:00 -0300 1) a";
    let colour = format!("\u{1b}[33m{line}\u{1b}[0m\n{line}\n");
    let email = "abcdef01 (<bo@example.invalid> yesterday 1) a\n";
    let mixed = format!("{line}\nnot a line\n");
    let ends = format!("{line}\r\n{line}\r\n");
    for input in ["", "\n", "\n\n", "a", "one\ntwo\n", "fatal: no such path\n", &colour, email, &mixed] {
        assert_eq!(short(input), None, "{input:?}");
    }
    short(&ends);
    let broken = b"abcdef01 (Bo 2023-01-02 00:00:00 -0300 1) \xff\n";
    assert_eq!(run(&[], broken).stdout, broken);
    let large = vec![b'a'; 21 * 1024 * 1024];
    assert!(run(&[], &large).stdout == large);
    for words in [&["json"][..], &["--back", "x"]] {
        assert_eq!(run(words, b"x").status.code(), Some(2));
    }
}

/// Claude Code cuts what is empty at the end. The number of an empty last line then ends with the bracket.
#[test]
fn every_ending_comes_back() {
    let lines = "abcdef01 (Bo 2023-01-02 00:00:00 -0300 1) a\nabcdef01 (Bo 2023-01-02 00:00:00 -0300 2) ";
    for (last, shown) in [("b", "2:b"), ("", "2:"), ("  ", "2:"), ("x)", "2:x)"), ("x:", "2:x:"), ("(3)", "2:(3)")] {
        let whole = format!("{lines}{last}");
        let wanted = format!("abcdef01 (Bo 2023-01-02 00:00:00 -0300)\n1:a\n{shown}");
        assert_eq!(short(whole.trim_end()), Some(wanted), "{last:?}");
        let with_break = short(&format!("{whole}\n")).expect("shorter");
        assert_eq!(with_break.trim_end(), format!("abcdef01 (Bo 2023-01-02 00:00:00 -0300)\n1:a\n{shown}"));
        assert_eq!(short(&format!("{whole}\n\n")), None);
    }
}

/// Random lines come back byte for byte, and broken ones never make the program fail.
#[test]
fn random_blames_come_back_or_stay() {
    let mut dice = Dice(0x51_57);
    let mut shorter = 0;
    for _ in 0..1_000 {
        let odd = [0, 10, 60][dice.roll(3)];
        let (mut text, _) = blamed(&mut dice, odd);
        if dice.roll(2) == 0 {
            text.pop();
        }
        shorter += usize::from(short(&text).is_some());
        let mut broken = text.into_bytes();
        let at = dice.roll(broken.len());
        broken[at] = b"\n :-()a1\t=\0~"[dice.roll(12)];
        short(&String::from_utf8_lossy(&broken));
        let done = run(&["--back"], &broken);
        assert!(done.status.success() && !String::from_utf8_lossy(&done.stderr).contains("internal"));
    }
    assert!(shorter > 600, "only {shorter} got shorter");
}

/// Reads the short text as a person would: the commit above a line made it, and its first mention says who and when.
#[test]
fn every_line_still_says_its_commit_author_and_time() {
    let mut dice = Dice(0x77_01);
    for _ in 0..500 {
        let (text, said) = blamed(&mut dice, 0);
        let Some(short) = short(&text) else { continue };
        let mut about = std::collections::HashMap::new();
        let mut commit = "";
        let mut seen = 0;
        for line in short.lines() {
            if let Some((number, rest)) = line.split_once(':').filter(|(n, _)| n.bytes().all(|b| b.is_ascii_digit())) {
                let want = &said[seen];
                let (author, time) = about[commit];
                assert_eq!((commit, author, time), (&*want.commit, want.author, want.time), "{short}");
                assert_eq!((number, rest), (&*want.number, want.text), "{short}");
                seen += 1;
                continue;
            }
            let (start, rest) = line.split_once(" (").unwrap_or((line, ""));
            commit = start.split(' ').next().unwrap();
            if !rest.is_empty() {
                let (author, time) = rest.strip_suffix(')').unwrap().split_at(rest.len() - 26);
                about.insert(commit, (author.trim_end(), time));
            }
        }
        assert_eq!(seen, said.len());
    }
}
