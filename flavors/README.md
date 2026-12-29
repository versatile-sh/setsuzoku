# flavors

Twelve filters that make a text shorter before a model reads it. Each reads the standard input and writes the standard output. No network, no settings.

| Program | For | What is lost |
|---|---|---|
| `page` | web pages | layout, scripts and most attributes, [as listed below](#flavors) |
| `flavors` | JSON | only the space outside of strings |
| `changes` | `git diff`, `git show` | the unchanged lines around a change, and a few ids |
| `lists` | `find`, `ls` | nothing |
| `blame` | `git blame` | nothing |
| `search` | `grep`, `git grep`, `rg` | nothing |
| `history` | `git log` | nothing |
| `paths` | `git ls-files` | nothing |
| `status` | `git status --short` | nothing |
| `counts` | `wc -l` with more than one file | nothing |
| `joined` | what a line of several commands printed | nothing |
| `log` | logs with a time in most lines | nothing, or with `--milliseconds` the digits of a time after the millisecond |

`search` and `joined` read the files that the output names, to be sure about a line. They never print anything from them. The others open no file.

`page` writes a web page in the manner of Markdown. It drops scripts, styles, comments, drawing paths, class names and most other attributes. It keeps every text, link address, image address and alt text, title, heading level, list, table cell, form field and option, and every block of code letter by letter with its language:

```
<h2 class="x">Install</h2><p>Read <a href="/guide" data-id="7">the guide</a>.</p>
```
```
## Install
Read [the guide](/guide).
```

It is the better form for a page with form fields, because Markdown drops what they hold. In [a test on 27 pages of documentation](https://github.com/versatile-sh/ai-tool-bench), work from it cost 39.6% less than from the HTML with 130 of 131 answers right; html-to-markdown cost 40.4% less with 131 right, and no difference between the two was proven. On saved pages that could not be fetched again, questions about fields, choices and links were answered right 48 of 48 times from the HTML, 46 from this form and 20 from Markdown; on questions about text and tables it was 30, 28 and 29 of 30. This form was not proven as good as the HTML there, and not worse either. It runs nothing of the page and fetches nothing. There is no way back to the HTML. It also drops `data-` attributes, event handlers, `meta` tags other than the description and the author, `link` tags, `srcset`, the marks for bold and italic, the address of a `javascript:` link, and the content of a `data:` address, which it writes as `data:`. It adds no space between two elements that only a style sheet keeps apart, so their words stand together. A page that cannot be read for sure (a comment, script, tag or quoted value that does not end, more than 512 levels, not UTF-8) stays as it is.

`flavors json` writes lists of similar objects as tables, and `flavors json --back` makes JSON again:

```
{"users": [{"id": 1, "name": "Ada", "v": 1.0}, {"id": 2, "name": "B, c", "v": "1.0"}]}
```
```
{"users":[2]{id,name,v}:
1,Ada,1.0
2,"B, c","1.0"
}
```

`lists find` writes the names that follow each other in one folder after that folder. Every line has the whole path from where the command started, so a path can be copied as it is printed. A name with a space stands in quotes, and `lists find --back` makes the same bytes again:

```
./src/deep/down/one.rs
./src/deep/down/two words.rs
./src/deep/up/three.rs
./src/deep/four.rs
```
```
./src/deep/down/: one.rs "two words.rs"
./src/deep/up/three.rs
./src/deep/four.rs
```

`lists ls` does it for `ls`, `ls -R` and `ls -l`. In a long list the first lines say what most rows have, and a row says only what differs:

```
total 24
drwxr-xr-x  3 ada staff  4096 Jul  1 12:48 .
drwxr-xr-x 12 ada staff  4096 Jul  1 12:49 ..
-rw-r--r--  1 ada staff   594 Jul  1 12:48 a file.ts
-rw-r--r--  1 ada staff 13802 Dec 24  2023 form.tsx
lrwxrwxrwx  1 ada staff     7 Jul  1 12:48 link -> form.tsx
```
```
ls -l of ada staff; Jul 1 12:48 unless said
a = drwxr-xr-x N size 4096 (N comes first)
no letter = -rw-r--r-- 1
c = lrwxrwxrwx 1
total 24
a 3 .
a 12 Jul 1 12:49 ..
594 a file.ts
13802 Dec 24 2023 form.tsx
c 7 link -> form.tsx
```

`blame` writes commit, author and time once above the lines that belong to them. When a commit comes again, its name is enough. `blame --back` makes the same bytes again:

```
^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100  9) use a;
abcdef01 (Bo           2023-01-02 00:00:00 -0300 10) let b = 1;
^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100 11) let c = 2;
```
```
^0a1b2c3 (Ada Lovelace 2026-12-24 10:12:33 +0100)
9:use a;
abcdef01 (Bo 2023-01-02 00:00:00 -0300)
10:let b = 1;
^0a1b2c3
11:let c = 2;
```

`changes diff` writes a file name once, and sign and line numbers once in front of each block of changed lines: the number of the first line, and for a block of more lines also of the last one. A block goes on until the next mark:

```
diff --git a/src/lib.rs b/src/lib.rs
index 0123456789..abcdef0123 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -9,3 +9,4 @@ fn first() {
     let c = 3;
-    old(a);
+    new(a);
+    new(b);
     let d = 4;
```
```
== src/lib.rs
@ fn first() {
-10:    old(a);
+10-11:    new(a);
    new(b);
```

`changes show` does the same for `git show`. Above it stands the commit in one line, `commit 0123456789 Ada Lovelace 2026-12-03`, and then its message.

`search` writes each path once above its lines. Only lines that follow each other in the same file are put together, and a single hit stays as it is. A line counts as a hit only when the file holds this text at this place, so a path with a colon or a number in its name is no trouble:

```
src/deep/one.rs:2:fn first() {}
src/deep/one.rs-3-
src/deep/two.rs:4:fn second() {
```
```
== src/deep/one.rs
2:fn first() {}
3-
src/deep/two.rs:4:fn second() {
```

`history` writes id, author and date of a commit in one line, and its message below. An author who comes again right after has no e-mail address the second time. The columns of `--stat` lose the space that only makes them straight, and the head of a change with `-p` becomes one line:

```
commit 0123456789abcdef0123456789abcdef01234567
Author: Ada Lovelace <ada@example.org>
Date:   Thu Dec 24 10:12:33 2026 +0100

    Say it once

 src/deep/one.rs |  2 ++
 a.md            | 10 +++++-----
```
```
commit 0123456789abcdef0123456789abcdef01234567, Ada Lovelace <ada@example.org>, Thu Dec 24 10:12:33 2026 +0100
 Say it once
 src/deep/one.rs | 2 ++
 a.md | 10 +++++-----
```

`paths` writes names of one folder after it, like `lists find`, and at least four names without a folder after `.:`. `status` does the same for files with the same two letters, and `counts` keeps the space of the column in its first line only:

```
 M src/deep/one.rs
 M src/deep/two.rs
```
```
 M src/deep/: one.rs two.rs
```

`joined --line LINE` gets the output of a whole line of the shell and uses these forms, and those for `ls -l` and `git blame`, where it is sure which command printed what. It does not use the form of `changes`, because that one leaves something out. Plain `ls DIR` stays as it is there, because its names do not say their folder. A line `==` ends a group where the next line could be read as part of it. [The design](../docs/DESIGN.md#one-step-of-a-joined-line-tried-and-rejected) has its rules.

`log` writes the time of a line only as far as it differs from the line above, and gives a name to a text that many lines start with. The first line of the answer says how to read it. `log --back` makes the same bytes again:

```
2026-01-02T03:04:05.120Z [worker-1] [net.example.Registry]: loaded item 7
2026-01-02T03:04:05.120Z [worker-1] [net.example.Registry]: loaded item 8
2026-01-02T03:04:05.450Z [worker-1] [net.example.Registry]: loaded item 9
2026-01-02T03:04:06.450Z it broke
    at Main.run(Main.java:12)
```
```
~1 = [worker-1] [net.example.Registry]: loaded item 
--
=2026-01-02T03:04:05.120Z [worker-1] [net.example.Registry]: loaded item 7
~1 8
.450 ~1 9
03:04:06.450 it broke
|    at Main.run(Main.java:12)
```

**What it cuts in the middle:** a time that shares its second with the line above, and a path, a network address or a `name=value` pair where a name ends inside it. Nothing is lost, but a reader has to put these together.

The example leaves out the first line. A log of so few lines stays as it is, because that line would cost more than it saves. When a whole line without a time comes again and again, it gets a name as well. A line that is written in full does not get a name for its start. A log with fewer than five times, or larger than 2 MB, stays as it is too.

**What `changes` leaves out:** the unchanged lines around a change, as `git diff -U0` does, and the ids of the two versions of a file. For a commit also the e-mail, the hour, and the id after its tenth letter. Everything else stays: each changed line letter by letter, new and old names, modes, and a missing line break at the end.

**Empty lines at the end.** Claude Code cuts what is empty at the end of an output, before a program reads it and again before Claude reads the result. So `changes` accepts a last hunk that misses only unchanged empty lines: its head counts them, at most three, and as many on both sides. A cut with other numbers leaves the output as it is. When the short form would end in an empty line that was added or removed, it says `\ End of the change` after it, so that nothing can be cut. `blame` accepts an empty last line without the space after its bracket, and the way back gives the same bytes. `lists` needed no change.

**They check themselves in every call.** Each reads its own output again and compares it with what it read from the input: JSON value by value in its exact spelling, lists and `git blame` byte by byte, a diff line by line with file, sign and number. When one thing is missing, or the input is broken, larger than 20 MB or of another kind, it prints the input unchanged and says why on the standard error. JSON loses only the space outside of strings. `page` looks in its answer for every word of the page in its order, and for the addresses and the values of fields, and prints the page unchanged when one is missing.

**Claude has read some of these forms.** For `find`, `ls`, `git diff`, `git show` and `git blame` see [the exams](EXAM.md). For `search`, `history`, `paths` and `joined`, [a later test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/new-forms-result/README.md) says that Claude reads them as well. `status` and `counts` were tested only inside joined lines. For `log`, [a test of whole jobs](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/work-pasted-log.md) says that pasted logs cost 11% less with it and that as many answers are right. It still asks you first, because it cuts many clock times and some paths, network addresses and `name=value` pairs in the middle. A test on new logs, with the facts to look for fixed before it runs, could change that; nobody has made it yet. For the other forms of this paragraph no test proves a lower price of a whole job.

**Nothing is switched on** before the benchmark has proven it in whole jobs. [The exams they took so far](EXAM.md).

`./build.sh` (Docker) builds the programs that a release publishes, one file for each in `dist/`, and prints the SHA-256 of each. Each hash stands in the unit file of the same name in `units/`, so a change of the source needs a new hash in the same commit. They are separate programs so that a change of one leaves the others, and what was tested with them, as they were. To try one: `setsuzoku unit add units/lists.toml --from flavors/dist/lists`.

A new program needs its folder in `src/bin/` and its unit file. The build, the release and the checks find it there.

## Words that wait for their test

`words/` has two texts of ours for the start of a session: `short-replies` and `less-code`. **Nobody has measured them.** No table names them, no release carries their descriptions, and a new one is off. To try one:

```sh
setsuzoku unit add flavors/words/short-replies.toml --from flavors/words/short-replies.txt
setsuzoku switch short-replies.words on
setsuzoku setup --yes
```

Only one text can speak at the start of a session. With two on, neither does. Each has at most 240 letters, about 60 tokens, and a test holds that limit. Helpers that Claude starts do not get the text.

Tests: `cargo test --locked`. For 19 real files: `./corpus/fetch.sh && cargo test --release -- --ignored`.
