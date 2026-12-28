//! `changes` on made-up diffs. Expected texts are written by hand, or by a second writer that shares no code with it.

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_changes"))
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

fn shortened(kind: &str, diff: &str) -> String {
    let done = run(&[kind], diff.as_bytes());
    assert!(done.status.success() && done.stderr.is_empty(), "{}\n{diff}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).expect("text")
}

fn stays(kind: &str, diff: impl AsRef<[u8]>, why: &str) {
    let done = run(&[kind], diff.as_ref());
    assert!(done.status.success());
    assert_eq!(String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(diff.as_ref()));
    let said = String::from_utf8_lossy(&done.stderr).into_owned();
    assert!(said.starts_with("changes: input unchanged: ") && said.contains(why), "{said}");
}

const TWO_FILES: &str = "\
diff --git a/src/lib.rs b/src/lib.rs
index 0123456789..abcdef0123 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -7,7 +7,8 @@ fn first() {
     let a = 1;
     let b = 2;
     let c = 3;
-    old(a);
+    new(a);
+    new(b);
     let d = 4;

     let e = 5;
@@ -30,4 +31,3 @@ fn first() {
     let f = 6;
-    gone();
     let g = 7;
     let h = 8;
@@ -40,2 +40,3 @@ fn second() {
     let i = 9;
+
     let j = 10;
diff --git a/a file.md b/a file.md
new file mode 100644
index 0000000000..abcdef0123
--- /dev/null
+++ b/a file.md\t
@@ -0,0 +1,2 @@
+# Title
+- a point
";

#[test]
fn each_block_has_its_sign_and_line_once() {
    let short = "\
== src/lib.rs
@ fn first() {
-10:    old(a);
+10-11:    new(a);
    new(b);
-31:    gone();
@ fn second() {
+41:
== a file.md (new file mode 100644)
+1-2:# Title
- a point
";
    assert_eq!(shortened("diff", TWO_FILES), short);
    assert_eq!(shortened("diff", TWO_FILES.trim_end()), short);
}

/// A reader counted to the last line of a removed block and missed by one, so the head says it.
#[test]
fn a_block_of_several_lines_says_its_first_and_last_line() {
    let body: String = (0..33).map(|n| format!("-line {n}\n")).collect();
    let diff = format!("{HEAD}@@ -1031,33 +1031 @@\n{body}+one\n");
    let short = shortened("diff", &diff);
    assert!(short.starts_with("== src/x\n-1031-1063:line 0\nline 1\n"), "{short}");
    assert!(short.ends_with("\nline 32\n+1031:one\n"), "{short}");
}

#[test]
fn what_git_says_about_a_file_stays() {
    let diff = "\
diff --git a/old.png b/new.png
similarity index 90%
rename from old.png
rename to new.png
index 0123456789..abcdef0123 100644
Binary files a/old.png and b/new.png differ
diff --git a/run.sh b/run.sh
old mode 100644
new mode 100755
diff --git a/x.txt b/x.txt
index 0123456789..abcdef0123 100644
--- a/x.txt
+++ b/x.txt
@@ -1 +1 @@
-the end
\\ No newline at end of file
+the end
";
    let short = "\
== new.png (similarity index 90%, rename from old.png, Binary files a/old.png and b/new.png differ)
== run.sh (old mode 100644, new mode 100755)
== x.txt
-1:the end
\\ No newline at end of file
+1:the end
";
    assert_eq!(shortened("diff", diff), short);
}

#[test]
fn other_letters_and_no_letters_before_a_name() {
    for (old, new) in [("i/", "w/"), ("c/", "i/"), ("", "")] {
        let diff = TWO_FILES.replace("a/src", &format!("{old}src")).replace("b/src", &format!("{new}src"));
        assert!(shortened("diff", &diff).starts_with("== src/lib.rs\n"), "{old} {new}");
    }
}

#[test]
fn a_line_that_looks_like_a_mark_keeps_the_original() {
    let lines =
        ["== src/lib.rs", "@ fn second() {", "-12:x", "+7:", "-12-14:x", "+7-8:", "\\ No newline at end of file"];
    for line in lines {
        stays("diff", TWO_FILES.replace("+    new(b);", &format!("+{line}")), "looks like a mark");
    }
    let first_of_a_block = TWO_FILES.replace("+    new(a);", "+-12:x");
    assert!(shortened("diff", &first_of_a_block).contains("\n+10-11:-12:x\n"));
}

#[test]
fn what_it_does_not_know_stays() {
    let head = "diff --git a/x b/x\nindex 0123456789..abcdef0123 100644\n--- a/x\n+++ b/x\n";
    for (diff, why) in [
        ("".to_string(), "does not begin with"),
        (" src/lib.rs | 2 +-\n 1 file changed, 1 insertion(+), 1 deletion(-)\n".into(), "does not begin with"),
        ("commit 0123456789012345678901234567890123456789\n".into(), "does not begin with"),
        ("diff --cc x\nindex 01,23..45\n--- a/x\n+++ b/x\n@@@ -1,1 -1,1 +1,2 @@@\n".into(), "does not begin with"),
        (format!("{head}@@@ -1 -1 +1 @@@\n"), "not a line about a file"),
        (format!("{head}@@ -1,3 +1,3 @@\n a\n-b\n"), "the end is missing"),
        (format!("{head}@@ -1 +1 @@\n-a\n+b\n+c\n"), "not a line of git diff"),
        (format!("{head}@@ -1 +1 @@\n-a\n-b\n"), "not a line of a hunk"),
        (format!("{head}@@ -one +1 @@\n-a\n"), "not the head of a hunk"),
        ("diff --git \"a/\\303\\251\" \"b/\\303\\251\"\nnew file mode 100644\n".into(), "which file is it"),
        ("diff --git a/x b/y\nindex 0123456789..abcdef0123 100644\n".into(), "which file is it"),
        ("diff --git a/x b/x\nGIT binary patch\nliteral 3\n".into(), "not a line about a file"),
    ] {
        stays("diff", diff, why);
    }
    stays("diff", b"diff --git a/x b/x\n\xff\n", "not UTF-8");
    stays("diff", "x\n".repeat(11 * 1024 * 1024), "larger than 20 MB");
}

#[test]
fn a_wrong_word_is_an_error() {
    assert_eq!(run(&["log"], b"").status.code(), Some(2));
    assert_eq!(run(&[], b"").status.code(), Some(2));
    assert!(run(&["--version"], b"").stdout.starts_with(b"changes "));
}

const COMMIT: &str = "\
commit 0123456789abcdef0123456789abcdef01234567
Author: Ada Lovelace <ada@example.org>
Date:   Thu Dec 3 10:12:33 2026 +0100

    Count from one

    == is no mark in a message, and neither is
    +7:

";

#[test]
fn a_commit_keeps_id_author_day_and_message() {
    let short = "\
commit 0123456789 Ada Lovelace 2026-12-03
Count from one

== is no mark in a message, and neither is
+7:
";
    let whole = format!("{COMMIT}{TWO_FILES}");
    let plain = COMMIT.replace("    == is", "    This is");
    let short = short.replace("== is", "This is");
    let changes = shortened("diff", TWO_FILES);
    assert_eq!(shortened("show", &format!("{plain}{TWO_FILES}")), format!("{short}{changes}"));
    stays("show", whole, "looks like a mark");
    assert_eq!(
        shortened("show", &format!("{plain}{TWO_FILES}\n{plain}{TWO_FILES}")),
        format!("{short}{changes}").repeat(2)
    );
}

#[test]
fn a_commit_without_changes_and_another_way_to_write_the_time() {
    let commit =
        COMMIT.replace("    == is", "    This is").replace("Thu Dec 3 10:12:33 2026 +0100", "2026-12-03 10:12");
    let commit = commit.replace("01234567\nAuthor", "01234567 (HEAD -> main)\nMerge: 0123456 abcdef0\nAuthor");
    let short = shortened("show", &commit);
    assert!(
        short.starts_with(
            "commit 0123456789 Ada Lovelace 2026-12-03 10:12 (HEAD -> main)\nMerge: 0123456 abcdef0\nCount"
        ),
        "{short}"
    );
}

#[test]
fn what_is_no_commit_stays() {
    for (text, why) in [
        ("fn main() {}\n".to_string(), "does not begin with"),
        (TWO_FILES.into(), "does not begin with"),
        ("commit to a plan\n".into(), "a short commit id"),
        (COMMIT.replace("Date: ", "AuthorDate: "), "not a line about a commit"),
        (COMMIT.replace("Author: Ada Lovelace <ada@example.org>\n", ""), "without author and date"),
        (format!("{COMMIT} src/lib.rs | 2 +-\n"), "not a line of git diff"),
        (format!("{COMMIT}diff --cc x\nindex 01,23..45\n"), "not a line of git diff"),
    ] {
        stays("show", text, why);
    }
}

/// Random files with random changes. The second writer knows the changes, and does not read them from the diff.
#[test]
fn many_random_diffs() {
    let mut state = 20_261_226_u64;
    let mut below = move |most: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as usize % most
    };
    let texts = ["", "    return x;", "\tif a {", "-- a note", "++i;", "1:2", "é ü 漢字", "}", " ", "a line\r"];
    for _ in 0..400 {
        let (mut diff, mut short) = (String::new(), String::new());
        for file in 0..=below(3) {
            let name = format!("dir/file {file}.rs");
            write!(
                diff,
                "diff --git a/{name} b/{name}\nindex 0123456789..abcdef0123 100644\n--- a/{name}\n+++ b/{name}\n"
            )
            .unwrap();
            writeln!(short, "== {name}").unwrap();
            let (mut old, mut new, mut place) = (1, 1, 0);
            for _ in 0..=below(4) {
                let skipped = below(50);
                (old, new) = (old + skipped, new + skipped);
                let (from_old, from_new, mut body) = (old, new, String::new());
                let here = below(3);
                if here > 0 && here != place {
                    place = here;
                    writeln!(short, "@ fn place_{here}()").unwrap();
                }
                for block in 0..=below(3) {
                    for _ in 0..below(3) + usize::from(block > 0) {
                        writeln!(body, " {}", texts[below(texts.len())]).unwrap();
                        (old, new) = (old + 1, new + 1);
                    }
                    let (gone, come) = (below(4), 1 + below(4));
                    for (sign, count) in [('-', gone), ('+', come)] {
                        for at in 0..count {
                            let text = texts[below(texts.len())];
                            let line = if sign == '-' { &mut old } else { &mut new };
                            writeln!(body, "{sign}{text}").unwrap();
                            let last = if count > 1 { format!("-{}", *line + count - 1) } else { String::new() };
                            let start = if at == 0 { format!("{sign}{line}{last}:") } else { String::new() };
                            writeln!(short, "{start}{text}").unwrap();
                            *line += 1;
                        }
                    }
                }
                let place = if here > 0 { format!(" fn place_{here}()") } else { String::new() };
                writeln!(diff, "@@ -{from_old},{} +{from_new},{} @@{place}", old - from_old, new - from_new).unwrap();
                diff += &body;
            }
        }
        if short.trim_end().len() + 1 < short.len() {
            short += END;
        }
        assert_eq!(shortened("diff", &diff), short, "{diff}");
    }
}

const END: &str = "\\ End of the change\n";

const HEAD: &str = "diff --git a/src/x b/src/x\nindex 0123456789..abcdef0123 100644\n--- a/src/x\n+++ b/src/x\n";

/// Claude Code cuts empty lines at the end of what it hands over, and of what it gets back.
#[test]
fn every_ending_arrives_after_the_cut() {
    for (block, short) in [
        ("-a\n+b\n", "-1:a\n+1:b\n".to_string()),
        ("-a\n+b\n+\n", format!("-1:a\n+1-2:b\n\n{END}")),
        ("-a\n+b\n+\n+\n", format!("-1:a\n+1-3:b\n\n\n{END}")),
        ("-a\n+\n", "-1:a\n+1:\n".to_string()),
        ("-a\n-\n", format!("-1-2:a\n\n{END}")),
        ("+b\n-a\n-\n", format!("+1:b\n-1-2:a\n\n{END}")),
        ("-a\n+b\n+\\ x\n", String::new()),
    ] {
        let count = |sign| block.lines().filter(|line| line.starts_with(sign)).count();
        for empty in 0..=3 {
            let (old, new) = (count('-') + empty, count('+') + empty);
            let whole = format!("{HEAD}@@ -1,{old} +1,{new} @@\n{block}{}", " \n".repeat(empty));
            for text in [&*whole, whole.trim_end_matches('\n'), whole.trim_end()] {
                if short.is_empty() {
                    stays("diff", text, "looks like a mark");
                    continue;
                }
                let done = shortened("diff", text);
                assert_eq!(done, format!("== src/x\n{short}"), "{text:?}");
                assert_eq!(done.trim_end().len() + 1, done.len(), "{done:?}");
                let shown = format!("{COMMIT}{text}").replace("    == is", "    This is");
                assert!(shortened("show", &shown).ends_with(&done), "{shown:?}");
            }
            if !short.is_empty() {
                assert_eq!(shortened("diff", &format!("{whole}\n")), format!("== src/x\n{short}"));
            }
            stays("diff", format!("{whole}\n\n"), "");
        }
    }
}

#[test]
fn an_end_that_misses_more_than_empty_lines_stays() {
    for (ranges, body) in [
        ("-1,5 +1,5", "-a\n+b"),
        ("-1,3 +1,2", "-a\n+b"),
        ("-1,2 +1,3", "-a\n+b"),
        ("-1,5 +1,5", "-a\n+b\n c"),
        ("-1,3 +1,3", "-a\n+b\n c\n"),
    ] {
        stays("diff", format!("{HEAD}@@ {ranges} @@\n{body}"), "the end is missing");
    }
}

#[test]
fn a_line_that_looks_like_the_end_keeps_the_original() {
    let text = format!("{HEAD}@@ -1 +1,2 @@\n-a\n+b\n+{END}");
    stays("diff", text, "looks like a mark");
}
