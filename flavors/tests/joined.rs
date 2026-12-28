//! `search`, `history`, `paths` and `joined`: which lines get a short form, which never do, and that each one comes back.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const SEARCH: &str = env!("CARGO_BIN_EXE_search");
const HISTORY: &str = env!("CARGO_BIN_EXE_history");
const PATHS: &str = env!("CARGO_BIN_EXE_paths");
const STATUS: &str = env!("CARGO_BIN_EXE_status");
const COUNTS: &str = env!("CARGO_BIN_EXE_counts");
const JOINED: &str = env!("CARGO_BIN_EXE_joined");
const ID: &str = "0123456789abcdef0123456789abcdef01234567";

/// A folder with files, where a command of the test could have run.
struct Place(PathBuf);

impl Place {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("a new folder");
            std::fs::write(path, text).expect("a new file");
        }
        std::fs::create_dir_all(&root).expect("a new folder");
        Self(root)
    }

    fn run(&self, program: &str, args: &[&str], input: &str) -> Output {
        let mut child = Command::new(program)
            .args(args)
            .current_dir(&self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let mut to = child.stdin.take().expect("a pipe");
        let input = input.to_owned();
        let writer = std::thread::spawn(move || to.write_all(input.as_bytes()));
        let done = child.wait_with_output().expect("the program ends");
        writer.join().expect("no panic").ok();
        done
    }

    /// The short text after its way back made the same bytes, or nothing when the input came out as it was.
    fn short(&self, program: &str, args: &[&str], input: &str) -> Option<String> {
        let done = self.run(program, args, input);
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.success() && !said.contains("internal"), "{said}: {input:?}");
        let text = String::from_utf8(done.stdout).expect("text");
        if !said.is_empty() {
            assert_eq!(text, input, "{said}");
            return None;
        }
        let back = self.run(program, &["--back"], &text);
        assert_eq!(String::from_utf8_lossy(&back.stdout), input, "{text}");
        assert!(text.len() < input.len(), "{text}");
        Some(text)
    }

    fn line(&self, line: &str, input: &str) -> Option<String> {
        self.short(JOINED, &["--line", line], input)
    }
}

const CODE: &str = "use std::io;\nfn first() {}\n\nfn second() {\n    first();\n}\n";

fn code(name: &str) -> Place {
    Place::new(
        name,
        &[
            ("src/deep/one.rs", CODE),
            ("src/deep/two.rs", CODE),
            ("src/deep/three.rs", CODE),
            ("README.md", "# Title\nsrc/deep/one.rs\nsrc/deep/two.rs\n"),
            ("title.md", "# Title\n"),
            ("notes.txt", "src/deep/one.rs:2:fn first() {}\nsrc/deep/one.rs:4:fn second() {\n"),
        ],
    )
}

#[test]
fn each_path_stands_once_above_its_lines() {
    let place = code("above");
    let input = "src/deep/one.rs:2:fn first() {}\nsrc/deep/one.rs:4:fn second() {\nsrc/deep/two.rs:4:fn second() {\n\
                 src/deep/three.rs:1:use std::io;\nsrc/deep/three.rs:5:    first();\nBinary file src/x.bin matches\n";
    let wanted = "== src/deep/one.rs\n2:fn first() {}\n4:fn second() {\nsrc/deep/two.rs:4:fn second() {\n\
                  == src/deep/three.rs\n1:use std::io;\n5:    first();\nBinary file src/x.bin matches\n";
    assert_eq!(place.short(SEARCH, &[], input).as_deref(), Some(wanted));
    assert_eq!(place.short(SEARCH, &[], input.trim_end()).as_deref(), Some(wanted.trim_end()));
}

#[test]
fn lines_around_a_hit_and_lines_without_a_number_stay_with_their_file() {
    let place = code("around");
    let input = "src/deep/one.rs-1-use std::io;\nsrc/deep/one.rs:2:fn first() {}\nsrc/deep/one.rs-3-\n--\n\
                 src/deep/one.rs-4-fn second() {\nsrc/deep/one.rs:5:    first();\n--\n\
                 src/deep/two.rs-1-use std::io;\nsrc/deep/two.rs:2:fn first() {}\n";
    let wanted = "== src/deep/one.rs\n1-use std::io;\n2:fn first() {}\n3-\n--\n4-fn second() {\n5:    first();\n--\n\
                  == src/deep/two.rs\n1-use std::io;\n2:fn first() {}\n";
    assert_eq!(place.short(SEARCH, &[], input).as_deref(), Some(wanted));
    let input = "src/deep/one.rs:fn first() {}\nsrc/deep/one.rs:fn second() {\nsrc/deep/one.rs-    first();\n";
    let wanted = "== src/deep/one.rs\n:fn first() {}\n:fn second() {\n-    first();\n";
    assert_eq!(place.short(SEARCH, &[], input).as_deref(), Some(wanted));
}

#[test]
fn the_file_itself_says_where_a_path_ends() {
    let names = ["a:1:b.txt", "2023-10-24-x.md", "with space/ü 名.txt", "12", "a"];
    let text = "b.txt:2:one line\nsecond line here\r\nthird: 3:line here\n";
    let files: Vec<(&str, &str)> = names.iter().map(|name| (*name, text)).collect();
    let place = Place::new("ends", &files);
    for name in names.iter().filter(|name| name.len() > 2) {
        let input = format!("{name}:1:b.txt:2:one line\n{name}:2:second line here\r\n{name}-3-third: 3:line here\n");
        let wanted = format!("== {name}\n1:b.txt:2:one line\n2:second line here\r\n3-third: 3:line here\n");
        assert_eq!(place.short(SEARCH, &[], &input), Some(wanted), "{name}");
    }
}

#[test]
fn a_line_that_its_file_does_not_hold_is_no_hit() {
    let place = code("holds");
    for input in [
        "src/deep/one.rs:2:error: expected `;`\nsrc/deep/one.rs:4:error: expected `;`\n",
        "src/deep/one.rs:3:fn first() {}\nsrc/deep/one.rs:9:fn second() {\n",
        "src/gone.rs:2:fn first() {}\nsrc/gone.rs:4:fn second() {\n",
        "HEAD:src/deep/one.rs:2:fn first() {}\nHEAD:src/deep/one.rs:4:fn second() {\n",
    ] {
        assert_eq!(place.short(SEARCH, &[], input), None, "{input}");
    }
}

#[test]
fn a_commit_has_one_line_above_its_message() {
    let place = Place::new("commit", &[]);
    let commit =
        |who: &str, day: u8| format!("commit {ID}\nAuthor: {who}\nDate:   Thu Dec {day} 10:12:33 2026 +0100\n\n");
    let ada = "Ada, the First <ada@example.org>";
    let input = format!(
        "{}    One\n    \n      - two\n\n src/deep/one.rs |  12 +++++++-----\n b.png           | Bin 0 -> 9 bytes\n 2 files \
         changed, 7 insertions(+), 5 deletions(-)\n\n{}    Next\n\n{}    Last\n",
        commit(ada, 24),
        commit(ada, 25),
        commit("Bo <b@example.org>", 26),
    );
    let wanted = format!(
        "commit {ID}, {ada}, Thu Dec 24 10:12:33 2026 +0100\n One\n\n   - two\n src/deep/one.rs | 12 +++++++-----\n \
         b.png | Bin 0 -> 9 bytes\n 2 files changed, 7 insertions(+), 5 deletions(-)\n\
         commit {ID}, Ada, the First, Thu Dec 25 10:12:33 2026 +0100\n Next\n\
         commit {ID}, Bo <b@example.org>, Thu Dec 26 10:12:33 2026 +0100\n Last\n"
    );
    assert_eq!(place.short(HISTORY, &[], &input).as_deref(), Some(wanted.as_str()));
}

#[test]
fn a_merge_a_tag_and_the_changes_of_a_commit_come_back() {
    let place = Place::new("merge", &[]);
    let input = format!(
        "commit {ID} (HEAD -> main, tag: v1)\nMerge: 0123456 789abcd\nAuthor: A <a@b>\nDate:   2026-12-24\n\n    M\n\n\
         commit {ID}\nAuthor: A <a@b>\nDate:   2026-12-24\n\n    N\n\ndiff --git a/x y.rs b/x y.rs\nindex 0123456..789abcd \
         100644\n--- a/x y.rs\n+++ b/x y.rs\n@@ -1 +1 @@\n-a\n+b\ndiff --git a/n.rs b/n.rs\nnew file mode 100644\nindex \
         0000000..789abcd\n--- /dev/null\n+++ b/n.rs\n@@ -0,0 +1 @@\n+b\n"
    );
    let short = place.short(HISTORY, &[], &input).expect("it is shorter");
    assert!(
        short.contains("commit 0123456789abcdef0123456789abcdef01234567 (HEAD -> main, tag: v1), A <a@b>, 2026-12-24")
    );
    assert!(
        short.contains(
            "\ndiff x y.rs 0123456..789abcd 100644\n@@ -1 +1 @@\n-a\n+b\ndiff n.rs new 100644 0000000..789abcd\n@@"
        ),
        "{short}"
    );
}

#[test]
fn a_message_that_looks_like_files_or_commits_comes_back() {
    let place = Place::new("message", &[]);
    for said in [
        "    a | 3 +++\n    1 file changed, 3 insertions(+)",
        "    x\n    \n     a | 3 +++\n     1 file changed, 3 insertions(+)",
        "    commit 0123456789abcdef0123456789abcdef01234567, A <a@b>, today",
        "    ==\n    ==",
    ] {
        let one = format!("commit {ID}\nAuthor: A <a@b>\nDate:   today\n\n{said}\n");
        place.short(HISTORY, &[], &format!("{one}\n{one}\n{one}"));
    }
}

#[test]
fn names_of_one_folder_stand_after_it() {
    let place = Place::new("names", &[]);
    let input = ".github/a.yml\nLICENSE\nMakefile\nREADME.md\nmy file:\nsource/below/c d.rs\nsource/below/e.rs\n\"source/below/\\303\\274.rs\"\nsource/f.rs\n";
    let wanted = ".github/a.yml\n.: LICENSE Makefile README.md \"my file:\"\nsource/below/: \"c d.rs\" e.rs\n\"source/below/\\303\\274.rs\"\nsource/f.rs\n";
    assert_eq!(place.short(PATHS, &[], input).as_deref(), Some(wanted));
    assert_eq!(place.short(PATHS, &[], "one\ntwo\nthree\n"), None);
}

#[test]
fn a_line_of_commands_gets_each_form_in_its_place() {
    let place = code("place");
    let line = "git ls-files | head -50; echo ---; grep -rn 'fn ' src; grep -n Title title.md; git status --short";
    let input = "README.md\nsrc/deep/one.rs\nsrc/deep/three.rs\nsrc/deep/two.rs\n---\nsrc/deep/one.rs:2:fn first() {}\n\
                 src/deep/one.rs:4:fn second() {\n1:# Title\n M src/deep/one.rs";
    let wanted = "README.md\nsrc/deep/: one.rs three.rs two.rs\n---\n== src/deep/one.rs\n2:fn first() {}\n4:fn second() {\n\
                  ==\n1:# Title\n M src/deep/one.rs";
    assert_eq!(place.line(line, input).as_deref(), Some(wanted), "a number of another file is not below this one");
}

#[test]
fn a_text_that_only_looks_like_an_output_stays() {
    let place = code("looks");
    let list = "src/deep/one.rs\nsrc/deep/two.rs\n";
    let notes = "src/deep/one.rs:2:fn first() {}\nsrc/deep/one.rs:4:fn second() {\n";
    let log = format!("commit {ID}\nAuthor: A <a@b>\nDate:   today\n\n    N\n").repeat(3);
    for (line, input) in [
        ("cat README.md; git ls-files x", format!("# Title\n{list}")),
        ("sed -n '2,3p' README.md; find x", list.into()),
        ("grep src README.md; find x", list.into()),
        ("cat *.md; git ls-files x", list.into()),
        ("cat \"$F\"; git ls-files x", list.into()),
        ("python3 x.py; git ls-files x", list.into()),
        ("echo 'src/deep/one.rs\nsrc/deep/two.rs'; git ls-files x", list.into()),
        ("cat README.md | tr a a; git ls-files x", list.into()),
        ("grep -o 'src.*' README.md; git ls-files x", list.into()),
        ("cat README.md; git status", list.into()),
        ("cat README.md | cut -c1-15; git ls-files x", list.into()),
        ("head -c 32 README.md; git ls-files x", list.into()),
        ("printf '%s\n' src/deep/one.rs src/deep/two.rs; git ls-files x", list.into()),
        ("git show v1; git ls-files x", list.into()),
        ("git log --format=%s; git ls-files x", list.into()),
        ("set; git ls-files x", list.into()),
        ("cat notes.txt; grep -rn nothing src", notes.into()),
        ("cat notes.txt", notes.into()),
        ("awk 1 notes.txt; grep -rn nothing src", notes.into()),
        ("F=notes.txt; cat \"$F\"; grep -rn nothing src", notes.into()),
        ("for f in *.txt; do cat $f; done; grep -rn nothing src", notes.into()),
        ("ls | xargs cat; grep -rn nothing src", notes.into()),
        ("(cat notes.txt); grep -rn nothing src", notes.into()),
        ("cat log.txt; git log -1", log.clone()),
        ("./show; git log -1", log.clone()),
        ("git show HEAD:log.txt; git log -1", log.clone()),
        ("git log --format=%B -3; git log", log.clone()),
        ("cat log.txt", log),
    ] {
        if line.starts_with("cat log.txt") {
            Place::new("looks", &[("log.txt", &input)]);
        }
        assert_eq!(place.line(line, &input), None, "{line}");
    }
}

#[test]
fn names_of_another_folder_do_not_stand_after_the_point() {
    let files = ["a", "b", "c", "d", "sub/a", "sub/b", "sub/c", "sub/d", "sub/deep/one", "sub/deep/two"];
    let place = Place::new("point", &files.map(|name| (name, "")));
    let input = "sub/deep/one\nsub/deep/two\na\nb\nc\nd\n";
    let deep = "sub/deep/: one two\n";
    for (line, wanted) in [
        ("find sub; ls", format!("{deep}.: a b c d\n")),
        ("find sub; cd .; ls", format!("{deep}.: a b c d\n")),
        ("find sub; ls sub", format!("{deep}a\nb\nc\nd\n")),
        ("find sub; cd sub; ls", format!("{deep}a\nb\nc\nd\n")),
    ] {
        assert_eq!(place.line(line, input), Some(wanted), "{line}");
    }
    assert_eq!(place.line("find sub; cd ~/x; ls", input), None);
}

#[test]
fn what_stands_after_a_message_is_no_part_of_it() {
    let place = code("after");
    let log = format!(
        "commit {ID}\nAuthor: Ada Lovelace <ada@example.org>\nDate:   Thu Dec 24 10:12:33 2026 +0100\n\n    N\n"
    );
    let short = place.line("git log -1; git status --short", &format!("{log} M src/deep/one.rs\n")).expect("shorter");
    assert!(short.ends_with("+0100\n N\n==\n M src/deep/one.rs\n"), "{short}");
}

/// Four spaces begin a line of a message, and also a count of `wc` or a line of code in a change.
#[test]
fn a_line_below_a_message_that_looks_like_one_more_keeps_the_commit_as_it_is() {
    let place = code("below");
    let log = format!("commit {ID}\nAuthor: Ada Lovelace <ada@example.org>\nDate:   today\n\n    N\n");
    let code = format!("{log}    let a = 1;\n+    let b = 2;\n");
    assert_eq!(place.line("git log -1; wc -l x y", &format!("{log}    45 x\n  1200 y\n  1245 total\n")), None);
    assert_eq!(place.line("git log -1; wc x", &format!("{log}      6      12      80 x\n")), None);
    for line in ["git log -1; git diff | tail -2", "git log -1 && git show HEAD~1 | sed -n '9,10p'"] {
        assert_eq!(place.line(line, &code), None, "{line}");
    }
    assert!(place.line("git log -1; git diff | head -2", &format!("{log}diff --git a/x b/x\n")).is_some());
}

#[test]
fn a_long_list_and_a_blame_end_where_they_end() {
    let place = code("long");
    let row = |size: u32, name: &str| format!("-rw-r--r-- 1 ada staff {size} Dec 24 10:12 {name}\n");
    let list = format!(
        "total 24\n{}{}{}{}{}{}",
        row(10, "a"),
        row(11, "b"),
        row(12, "c"),
        row(13, "d"),
        row(14, "e"),
        row(15, "f")
    );
    let short = place.line("ls -l; grep -n Title README.md", &format!("{list}1:# Title\n")).expect("shorter");
    assert!(short.starts_with("ls -l of ada staff") && short.ends_with("15 f\n==\n1:# Title\n"), "{short}");
    let line = |n: u8| format!("abcdef01 (Ada Lovelace 2026-12-24 10:12:33 +0100 {n}) let a = {n};\n");
    let short = place.line(
        "git blame x | head -3; grep -n Title README.md",
        &format!("{}{}{}1:# Title\n", line(1), line(2), line(3)),
    );
    let wanted =
        "abcdef01 (Ada Lovelace 2026-12-24 10:12:33 +0100)\n1:let a = 1;\n2:let a = 2;\n3:let a = 3;\n==\n1:# Title\n";
    assert_eq!(short.as_deref(), Some(wanted));
}

#[test]
fn a_cut_line_counts_only_when_something_cut_it() {
    let place = Place::new(
        "cut",
        &[("src/long name.txt", "a line that is long enough to be cut\nanother line that is long enough\n")],
    );
    let input = "src/long name.txt:1:a line that is long enou\nsrc/long name.txt:2:another line that is lo\n";
    assert_eq!(place.line("grep -rn line src", input), None);
    let short = place.line("grep -rn line src | cut -c1-44", input).expect("shorter");
    assert_eq!(short, "== src/long name.txt\n1:a line that is long enou\n2:another line that is lo\n");
}

#[test]
fn a_mark_in_the_text_itself_comes_back() {
    let place = code("mark");
    let hits = "src/deep/one.rs:2:fn first() {}\nsrc/deep/one.rs:4:fn second() {\n";
    for around in ["==\n", "== x\n1:y\n", "src/: a b\n", "--\n", "1:x\n", ":x\n", "-x\n", "\n", ".: a b c d\n"] {
        for input in [format!("{around}{hits}"), format!("{hits}{around}"), format!("{hits}{around}{hits}")] {
            place.line("grep -rn fn src; git status", &input);
        }
    }
}

#[test]
fn lines_in_any_order_come_back() {
    let place = code("order");
    let lines = [
        "src/deep/one.rs:2:fn first() {}",
        "src/deep/one.rs:4:fn second() {",
        "src/deep/one.rs-5-    first();",
        "src/deep/two.rs:fn second() {",
        "src/deep/one.rs",
        "src/deep/two.rs",
        "src/deep/three.rs",
        "README.md",
        "--",
        "==",
        "== src/deep/one.rs",
        "2:fn first() {}",
        ":x",
        "",
        " x",
        "    x",
        "commit 0123456789abcdef0123456789abcdef01234567",
        "commit 0123456789abcdef0123456789abcdef01234567, A <a@b>, today",
        "Author: A <a@b>",
        "Date:   today",
        " a | 3 +++",
        " 1 file changed, 3 insertions(+)",
        "diff --git a/x b/x",
        "index 0123456..789abcd 100644",
        "--- a/x",
        "+++ b/x",
        "@@ -1 +1 @@",
        "diff x 0123456..789abcd 100644",
        "src/deep/: one.rs two.rs",
        "-rw-r--r-- 1 ada staff 10 Dec 24 10:12 a",
        "total 24",
        "abcdef01 (Ada 2026-12-24 10:12:33 +0100 1) let a = 1;",
        "abcdef01 (Ada 2026-12-24 10:12:33 +0100)",
        "1:let a = 1;\r",
        " M src/deep/one.rs",
        " M src/deep/two.rs",
        " M src/deep/: one.rs two.rs",
        "  2 README.md",
        " 10 README.md",
        "10 README.md",
        " 12 total",
        "12 total",
    ];
    let whole = [(16, 4), (18, 1), (19, 1), (13, 1), (15, 1), (22, 5), (34, 2), (37, 2), (37, 4)];
    let mut seed = 7_u64;
    let mut next = |most: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % most as u64) as usize
    };
    for _ in 0..400 {
        let mut text = String::new();
        for _ in 0..1 + next(14) {
            let (from, count) = if next(3) == 0 { whole[next(whole.len())] } else { (next(lines.len()), 1) };
            for line in &lines[from..(from + count).min(lines.len())] {
                text.push_str(line);
                text.push('\n');
            }
        }
        if next(3) == 0 {
            text.pop();
        }
        place.line("ls -l; git ls-files; git log; git blame x; git status -s; wc -l *; grep -rn fn src", &text);
        for program in [SEARCH, HISTORY, PATHS, STATUS, COUNTS] {
            place.short(program, &[], &text);
        }
    }
}

#[test]
fn files_with_the_same_state_stand_after_it() {
    let place = Place::new("status", &[]);
    let input = " M LICENSE\n M src/a.rs\n M src/b c.rs\n?? src/new/\n?? src/x\nR  src/a -> src/b\nR  src/c -> src/d\n D src/e\n D src/f\n";
    let input = input.replace("b c.rs", "b.rs");
    let wanted =
        " M LICENSE\n M src/: a.rs b.rs\n?? src/new/\n?? src/x\nR  src/a -> src/b\nR  src/c -> src/d\n D src/: e f\n";
    assert_eq!(place.short(STATUS, &[], &input).as_deref(), Some(wanted));
}

#[test]
fn only_the_first_count_keeps_its_column() {
    let place = Place::new("counts", &[]);
    let input = "    3 a b.rs\n 1200 src/c.rs\n   17 total\n 1220 total\n";
    assert_eq!(place.short(COUNTS, &[], input).as_deref(), Some("    3 a b.rs\n1200 src/c.rs\n17 total\n1220 total\n"));
    for other in [
        "    3 a\n 1200 b\n 1204 total\n",
        "    3 a\n    3 total\n",
        "  3 a\n 12 b\n   15 total\n",
        "3 a\n2 b\n5 total\n",
    ] {
        assert_eq!(place.short(COUNTS, &[], other), None, "{other}");
    }
}

#[test]
fn states_and_counts_in_a_line_belong_to_files_that_are_there() {
    let place = code("states");
    let states = " M src/deep/one.rs\n M src/deep/two.rs\n";
    let counts = "   6 src/deep/one.rs\n   6 src/deep/two.rs\n  12 total\n";
    let both = format!("{counts}{states}");
    let wanted = "   6 src/deep/one.rs\n6 src/deep/two.rs\n12 total\n M src/deep/: one.rs two.rs\n";
    assert_eq!(place.line("wc -l src/deep/*.rs; git status --short", &both).as_deref(), Some(wanted));
    assert_eq!(place.line("git ls-files | xargs wc -l; git status --short", &both).as_deref(), Some(wanted));
    assert_eq!(place.line("./own; git status --short", &both), None);
    assert_eq!(place.line("git status", states), None);
    assert_eq!(place.line("wc -l x; git status -s", &both.replace("deep", "gone")), None);
}
