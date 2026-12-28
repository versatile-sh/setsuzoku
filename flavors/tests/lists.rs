use std::io::Write;
use std::process::{Command, Output, Stdio};

const KINDS: [&str; 2] = ["find", "ls"];

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lists"))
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
fn short(kind: &str, input: &str) -> Option<String> {
    let done = run(&[kind], input.as_bytes());
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() && !said.contains("internal"), "{said}: {input:?}");
    if !said.is_empty() {
        assert!(said.starts_with("lists: input unchanged: "), "{said}");
        assert!(done.stdout == input.as_bytes(), "{input:?}");
        return None;
    }
    let back = run(&[kind, "--back"], &done.stdout);
    let text = String::from_utf8(done.stdout).expect("text");
    assert!(back.stdout == input.as_bytes() && back.stderr.is_empty(), "{input:?}\n{text}");
    assert!(text.len() <= input.len() && text != input, "{input:?}\n{text}");
    Some(text)
}

struct Dice(u64);

type Make = fn(&mut Dice, usize) -> String;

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

/// Claude Code cuts line breaks at the end, so each text comes with none, with one, and as somebody else may print it.
#[test]
fn every_ending_comes_back() {
    let long = "total 8\n-rw-r--r-- 1 ada ada 12 Dec 24 10:12 one\n-rw-r--r-- 1 ada ada 13 Dec 24 10:12 two\n\
                -rw-r--r-- 1 ada ada 14 Dec 24 10:12 three";
    for (kind, text) in [
        ("find", "src/deep/one.rs\nsrc/deep/two.rs\nsrc/deep/three.rs"),
        ("ls", "one\ntwo\nthree"),
        ("ls", "src/some/folder:\ndeep\none\n\nsrc/some/folder/deep:\ntwo\nthree"),
        ("ls", "src/some/folder:\ndeep\none\n\nsrc/some/folder/deep:"),
        ("ls", long),
    ] {
        for breaks in 0..=3 {
            let done = short(kind, &format!("{text}{}", "\n".repeat(breaks)));
            assert!(done.is_some() || breaks > 1, "{text:?} with {breaks}");
            if let Some(done) = done.filter(|_| breaks < 2) {
                assert_eq!(done.trim_end().len() + breaks, done.len(), "{done:?}");
            }
        }
    }
}

#[test]
fn paths_stand_beside_each_other_after_their_folder() {
    let input = "./src/deep/down/one.rs\n./src/deep/down/two words.rs\n./src/deep/up/three.rs\n./src/deep/four.rs\n\
                 ./src/deep/five";
    let wanted = "./src/deep/down/: one.rs \"two words.rs\"\n./src/deep/up/three.rs\n./src/deep/: four.rs five";
    assert_eq!(short("find", input).as_deref(), Some(wanted));
}

/// A reader gave paths without their start when it stood once at the top.
#[test]
fn every_folder_line_has_the_whole_path_from_the_start_of_the_command() {
    let input = "docs/app/llms-full.txt/route.ts\ndocs/app/llms.txt/route.ts\ndocs/app/llms.txt/two.ts\n\
                 docs/lib/source.ts\ndocs/next.config.mjs\n";
    let wanted = "docs/app/llms-full.txt/route.ts\ndocs/app/llms.txt/: route.ts two.ts\ndocs/lib/source.ts\n\
                  docs/next.config.mjs\n";
    assert_eq!(short("find", input).as_deref(), Some(wanted));
    let mut dice = Dice(0x33_19);
    for _ in 0..200 {
        let text = found(&mut dice, 0);
        let Some(done) = short("find", &text) else { continue };
        for path in text.lines() {
            let (folder, name) = path.split_at(path.rfind('/').map_or(0, |at| at + 1));
            let is_there = done.lines().any(|line| {
                line == path
                    || line.strip_prefix(folder).is_some_and(|rest| {
                        rest.strip_prefix(": ").is_some_and(|names| names.split(' ').any(|one| one == name))
                    })
            });
            assert!(is_there, "{path}\n{done}");
        }
    }
}

#[test]
fn a_list_where_no_folder_comes_twice_in_a_row_stays() {
    assert_eq!(short("find", "src/a/one.rs\nsrc/b/two.rs\nsrc/a/three.rs\n"), None);
}

#[test]
fn names_stand_beside_each_other() {
    assert_eq!(short("ls", "Cargo.toml\nREADME.md\nsrc\n").as_deref(), Some("Cargo.toml README.md src\n"));
    assert_eq!(short("ls", "a b\nc\nd\n"), None, "the quotes would make it longer");
}

#[test]
fn each_folder_stands_before_its_names() {
    let input = "src/app:\nmain.rs\nview\n\nsrc/app/view:\nlist.rs\nold\n\nsrc/app/view/old:\n";
    let wanted = "in src/app:\n.: main.rs view\nview: list.rs old\nview/old:\n";
    assert_eq!(short("ls", input).as_deref(), Some(wanted));
    let two = "docs:\nindex.md\nstart.md\n\nsrc:\nmain.rs\nview.rs\n";
    assert_eq!(short("ls", two).as_deref(), Some("docs: index.md start.md\nsrc: main.rs view.rs\n"));
}

#[test]
fn a_long_list_says_what_repeats_once() {
    let input = "total 24\n\
                 drwxr-xr-x  3 ada staff  4096 Jul  1 12:48 .\n\
                 drwxr-xr-x 12 ada staff  4096 Jul  1 12:49 ..\n\
                 -rw-r--r--  1 ada staff   594 Jul  1 12:48 a file.ts\n\
                 -rw-r--r--  1 ada staff 13802 Dec 24  2023 form.tsx\n\
                 lrwxrwxrwx  1 ada staff     7 Jul  1 12:48 link -> form.tsx\n";
    let wanted = "ls -l of ada staff; Jul 1 12:48 unless said\n\
                  a = drwxr-xr-x N size 4096 (N comes first)\n\
                  no letter = -rw-r--r-- 1\n\
                  c = lrwxrwxrwx 1\n\
                  total 24\na 3 .\na 12 Jul 1 12:49 ..\n594 a file.ts\n13802 Dec 24 2023 form.tsx\nc 7 link -> form.tsx\n";
    assert_eq!(short("ls", input).as_deref(), Some(wanted));
}

#[test]
fn a_link_that_ends_with_a_line_break_is_no_new_folder() {
    let input = "total 8\n-rw-r--r--  1 ada staff   594 Jul  1 12:48 a\nlrwxrwxrwx  1 ada staff     7 Jul  1 12:48 b -> a\n\n\
                 -rw-r--r-- 14 ada staff 13802 Jul  1 12:48 c\n";
    assert!(short("ls", input).is_some());
}

#[test]
fn what_is_no_such_list_stays_as_it_is() {
    for kind in KINDS {
        for input in
            ["", "\n", "\n\n", "a", "a b/c d\n", "\u{1b}[31ma/b\u{1b}[0m\n", "a/b\r\na/c\r\n", "a\"b/c\na\"b/d\n"]
        {
            assert_eq!(short(kind, input), None, "{kind} {input:?}");
        }
        let broken = b"src/a/b\nsrc/a/\xff\n";
        assert_eq!(run(&[kind], broken).stdout, broken);
    }
    assert_eq!(run(&["yaml"], b"x").status.code(), Some(2));
    assert_eq!(run(&[], b"x").status.code(), Some(2));
}

const PLAIN: [&str; 6] = ["src", "main", "deep-er", "b.rs", "a", "x-1.go"];
const ODD: [&str; 15] =
    ["src", "a", "in", "in x:", ".", "..", "12", "3-4-", "x y", "é", "a:b", "b:", "ls -l", "\"", "./"];

fn path(dice: &mut Dice, odd: usize) -> String {
    let words = if dice.roll(100) < odd { &ODD[..] } else { &PLAIN[..] };
    let folders: Vec<&str> = (0..dice.roll(4)).map(|_| dice.pick(words)).collect();
    format!("{}{}/{}", dice.pick(&["", "./", "/"]), ["long/way/down", &folders.join("/")].join("/"), dice.pick(words))
}

fn found(dice: &mut Dice, odd: usize) -> String {
    let folders: Vec<String> = (0..dice.roll(4) + 1).map(|_| path(dice, odd)).collect();
    (0..dice.roll(14) + 1).map(|n| format!("{}/{n}.rs\n", folders[dice.roll(folders.len())])).collect()
}

fn named(dice: &mut Dice, odd: usize) -> String {
    let words = if dice.roll(100) < odd { &ODD[..] } else { &PLAIN[..] };
    let parts = dice.roll(4);
    if parts == 0 {
        return (0..dice.roll(9) + 1).map(|_| format!("{}\n", dice.pick(words))).collect();
    }
    let folders: Vec<String> = (0..parts)
        .map(|n| {
            let folder =
                if n > 0 && dice.roll(5) > 0 { format!("top/way/{}", dice.pick(words)) } else { "top/way".into() };
            let names: String = (0..dice.roll(6)).map(|_| format!("{}\n", dice.pick(words))).collect();
            format!("{folder}:\n{names}")
        })
        .collect();
    folders.join("\n")
}

fn listed(dice: &mut Dice, odd: usize) -> String {
    let count = dice.roll(12) + 1;
    let mut rows = Vec::new();
    for _ in 0..count {
        let mode = dice.pick(&["-rw-r--r--", "-rw-r--r--", "drwxr-xr-x", "lrwxrwxrwx", "-rwxr-xr-x.", "drwxrwxrwt+"]);
        let links = [1, 1, 1, 2, 14][dice.roll(5)];
        let owner = dice.pick(&["root", "root", "root", "a-long-one", "1000"]);
        let size = [4096, 4096, 7, 0, dice.roll(9_999_999)][dice.roll(5)].to_string();
        let day = dice.roll(31) + 1;
        let hour = dice.pick(&["12:48", "12:48", " 2023"]);
        let time = if dice.roll(3) > 0 {
            "Jul  1 12:48".into()
        } else {
            format!("{} {day:>2} {hour}", dice.pick(&["Jan", "Dec"]))
        };
        let odd_name = dice.pick(&["a b", " a", "x -> y", "Jul 1 12:48 x", "1", "a = b", "é", "= x", "7 Jan 1 2023 y"]);
        let name = if dice.roll(100) < odd { odd_name } else { dice.pick(&["src", "main.rs", ".git", "README.md"]) };
        rows.push((mode, links.to_string(), owner, size, time, name));
    }
    let links = rows.iter().map(|row| row.1.len()).max().unwrap_or(0);
    let owner = rows.iter().map(|row| row.2.len()).max().unwrap_or(0);
    let size = rows.iter().map(|row| row.3.len()).max().unwrap_or(0);
    let mut text = String::from(dice.pick(&["", "total 24\n", ".:\ntotal 0\n"]));
    for (mode, count, who, bytes, time, name) in &rows {
        text.push_str(&format!("{mode} {count:>links$} {who:<owner$} staff {bytes:>size$} {time} {name}\n"));
    }
    text
}

#[test]
fn random_lists_come_back_or_stay() {
    let mut dice = Dice(0x51_57);
    let long =
        |dice: &mut Dice, odd: usize| (0..dice.roll(2) + 1).map(|_| listed(dice, odd)).collect::<Vec<_>>().join("\n");
    let makers: [(&str, Make); 3] = [("find", found), ("ls", named), ("ls", long)];
    for (kind, make) in makers {
        let mut shorter = 0;
        for _ in 0..500 {
            let odd = [0, 10, 60][dice.roll(3)];
            let mut text = make(&mut dice, odd);
            if dice.roll(2) == 0 {
                text.pop();
            }
            shorter += usize::from(short(kind, &text).is_some());
            if text.is_empty() {
                continue;
            }
            let mut broken = text.into_bytes();
            let at = dice.roll(broken.len());
            broken[at] = b"\n :-/a1\t=\0~\""[dice.roll(12)];
            short(kind, &String::from_utf8_lossy(&broken));
            let done = run(&[kind, "--back"], &broken);
            assert!(done.status.success() && !String::from_utf8_lossy(&done.stderr).contains("internal"));
        }
        assert!(shorter > 200, "{kind} got shorter only {shorter} times");
    }
}

/// Everything that a reader could ask for stands in the short text as it is, not only in what the way back makes.
#[test]
fn every_name_size_and_time_can_still_be_read() {
    let mut dice = Dice(0x77_01);
    for _ in 0..300 {
        let text = found(&mut dice, 0);
        if let Some(short) = short("find", &text) {
            let words: Vec<&str> = short.split(['\n', ' ', '/']).collect();
            assert!(text.lines().all(|line| words.contains(&line.rsplit('/').next().unwrap())), "{text}\n{short}");
        }
        let text = listed(&mut dice, 0);
        if let Some(short) = short("ls", &text) {
            for line in text.lines().filter(|line| line.len() > 20) {
                let words: Vec<&str> = line.split_whitespace().collect();
                assert!(words.iter().all(|word| short.contains(word)), "{line}\n{short}");
            }
        }
    }
}

#[test]
fn a_very_long_list_stays_quick() {
    let paths: String = (0..100_000).map(|n| format!("src/folder{}/name{n}.rs\n", n / 20)).collect();
    let begin = std::time::Instant::now();
    assert!(short("find", &paths).is_some());
    let rows: String =
        (0..100_000).map(|n| format!("-rw-r--r-- 1 ada staff {:>7} Jul  1 12:48 name{n}\n", 1_000_000 + n)).collect();
    assert!(short("ls", &rows).is_some());
    assert!(begin.elapsed().as_secs() < 20);
}
