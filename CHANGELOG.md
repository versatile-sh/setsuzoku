# Changelog

## 0.3.1

**In short:** one command, `setsuzoku start`, sets up everything that we recommend. After `setsuzoku start`, with a yes to web pages, the 17 ways are on that made whole jobs cost 11% less in [our test](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/overall-usual-start.md). Before, a new install had nothing on until you added the tools one by one.

- **`setsuzoku start`** shows the whole list with sizes and addresses, asks once, and then adds the tools, each checked by its hash. A tool that fails or cannot run here is named with the reason, and the others go on. A second run changes nothing that is right already, and what you switched off or took away stays so.
- **Eleven of the 17 are on because the whole set was measured together.** Claude reads them as well as the plain output, and no saving is proven for any of them alone. `setsuzoku list` and the page say so beside each. They are on only through `start`: `setsuzoku table use` turns on what it did before.
- **What leaves something out is asked.** Two ways for pasted web pages belong to the set. Pasted JavaScript, pasted logs and a Claude Code with four built-in tools do not, and the 11% does not include them. The normal answer is no, and without a terminal the command for each is printed.
- **`setsuzoku back` takes a whole start back,** with the tools that it added.
- `setsuzoku list`, the page and the screen name this command first while nothing is installed. The plugin says it once, at the first start of a session, and downloads nothing.
- `setsuzoku unit add` refuses a tool for another processor before the download, and no longer after it. A unit file can say `processor` and `bytes`.

## 0.3.0

**In short:** in our test of whole jobs in 24 public projects, Setsuzoku with everything that we recommend made the work 11% cheaper and 10% faster, with 143 of 144 right answers with it and without it. **That is more than what is on right after the install.** The test had 17 ways on. Four of them are on by themselves once you add their tools, eleven you switch on, and two for web pages ask for your yes because a small part of the page is missing. [The page of the test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/overall-usual-start/README.md) names them all. New are two ways to install with one line (Claude Code, Homebrew), a program for arm64, a page with your own savings, pasted logs and web pages, and short forms for more commands. What can lose something or costs more stays off until you say yes.

- **Claude has read four of the new ways in [a test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/new-forms-result/README.md):** `search`, `history.log`, `paths.ls-files` and `joined.lines` say that Claude reads them as well. All stay off.
- **The addresses of a page pasted as Markdown stay as the page wrote them.** html-to-markdown wrote some anew, and one job of our overall test went wrong by that. That test ran without this repair. A unit file says `rewrites_addresses = true` for such a program.
- **The ledger keeps a line that it dropped or split before.** A call that waited too long for a rewrite of the ledger wrote no line, and a line that was still being written could be cut in two when older lines were added up.
- **A pasted web page goes to the way that suits it.** A page with form fields goes to `page.pasted-page` only, because Markdown drops what the fields hold. Every other page goes to `html-to-markdown.pasted-page` first. `paste --by WAY` takes one of them. You can say yes to both ways, and each keeps its own pages. A unit file says `form_fields = true` for a way that keeps the fields.
- **`setsuzoku page` shows every tool now.** What is on, what asks you first, what waits and what is left alone, each with its saving as a picture. A click opens the right answers, what is left out and the command that changes it. A moving picture at the top shows what the program is for. The settings and the usual commands stand beside the tools, and what was counted on this computer stands below. The page still loads nothing and runs no script.
- **Pasted JSON with a wide table goes to `jq.pasted-json`.** That is JSON that `flavors json` would write as a table of ten or more columns. All other JSON goes to `flavors.json` as before, and so does every JSON where jq is off or not installed. Old recordings gave a hint, and no proof, that such tables make Claude reason more. A test on new files is under way, and nobody has measured the price of the two ways together. Wide JSON that has no spaces already stays as it is, because jq cannot make it shorter. `paste --by WAY` takes one of them. A unit file says `wide_tables` for this.
- `lists find` writes the whole path on every line, from where the command started. In [the test with Claude](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md), 2 of 60 answers gave a path without the folder that stood once at the top. On the `find` commands of that test, in 21 projects, the short form is now 53% shorter than the plain output for a typical project, and was 60%.
- `changes diff` and `changes show` say the first and the last line number of a block of more than one line. In the same test, 2 answers counted to the last line and missed by one. It costs 1 to 2% more tokens than before.
- **Claude has read these forms in [a second test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-again-result/README.md).** In 34 public projects, `find`, `ls`, `git diff` and `git show` each kept the limit that was fixed before the first session. So `lists find`, `lists ls`, `changes diff` and `changes show` say that Claude reads them as well. One answer about `git show` was wrong only from the short form. The test says nothing about price or time, and none of these ways is on by itself. `git blame` did not change and was not asked again.
- `page`, a new way for web pages: the markup goes, and texts, addresses, headings, lists, tables, form fields and code stay. There is no way back to the HTML, and [what it leaves out](flavors/README.md) is listed. No test with Claude has measured it, so it is off.
- **Five new ways for the output of a command, and nothing is lost in any of them:** `search` for `grep`, `git grep` and `rg`, `history` for `git log`, `paths` for `git ls-files`, `status` for `git status --short` and `counts` for `wc -l`. On 26 public projects that were not used to make them and one of ours, a typical output had 17% to 23% fewer tokens for the searches, 12% for `git log`, 9% for `git log --stat`, 42% for `git ls-files`, 36% for `git status --short` and 18% for `wc -l` ([the exam](flavors/EXAM.md#search-history-paths-and-lines-of-several-commands-2026-12-28)).
- **`joined`, the first way for a line of several commands.** It reads what the whole line printed and shortens only the parts that it knows for sure; everything else stays as it was. A typical line had 18% fewer tokens. In 7,801 lines that were made to mislead it, no text of a file was taken for a hit, a path or a commit. For this a unit file can say `way = "line"`.
- These six are off, and `setsuzoku switch joined.lines on` turns one on. Whether a whole job costs less with them is not known, and Claude has not read `status` and `counts` in a test.
- `log`, a way for a pasted log that waits for your yes: a line says only what is new in its time, and a start that many lines share gets a name. The program makes the same log again from it, byte for byte, and Claude has to put cut texts together. On 96 pasted logs that were not used to make it, a typical one had 32% fewer tokens ([the exam](flavors/EXAM.md#logs-2026-12-29)). In [the test with Claude](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/work-pasted-log.md), 24 logs of 24 server programs with five wordings each, whole jobs cost 11% less, and 118 of 120 were right with it and 118 without it. The first words came 14% later, and no job is proven faster. In [the test of the single texts](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/flavors-log.md), some texts are cut in the middle: 1,417 of 1,998 clock times with a part of a second, 387 of 1,013 `name=value` pairs, 66 of 244 paths and 14 of 129 network addresses. So `paste` uses it only after you accept that, for a log of 3,000 to 30,000 bytes. **Still open:** a test on new logs, with the facts to look for fixed before it runs, could let it be on by itself.
- A unit file can say in plain words what a way gives up, with `loss`, also where a test has counted the loss. The question to you uses these words with the counts of the test.
- The list of tested tools that are not installed no longer names Setsuzoku itself. Two tests of one tool for the same work now say which test they are.
- `paste` knows a log without being told: at least 5 lines and 3 of 5 have a time near their start. A table, a diff, a list of files, subtitles, code and prose with times stay as they are. `--as log` is new, a file that ends in `.log` is a log and no longer plain text, and a file that ends in `.txt` is judged by what it holds. A unit file can say `kind = "log"`.
- For every pasted text whose way back is compared by bytes, the white space at the end counts too.
- A small ledger on your computer: for each handled call its time, the way, the bytes before and after, how it ended and how long it took. Where a way made a longer text and the original was given, it also keeps that length. It never holds a text, a path or a command line, and nothing is sent anywhere. `setsuzoku page` opens one page from it, with losses as clear as gains, and so does `l` in the screen; `setsuzoku ledger off` and `clear` stop and empty it.
- Three new sentences for the end of a request, `+holes`, `+defects` and `+decided`. All three are off until you accept them. **`+holes` is tested in whole jobs:** 59 of 60 small services had nothing left to repair with it and 3 of 60 without it, and a job cost 72% more and took more than twice the time. The page of that test is still being written. Nobody has tested `+defects` and `+decided` in whole jobs.
- A notice with the measured price of four skills when one of them starts: `blast-radius`, `unslop`, `code-review-and-quality` and `security-and-hardening`. It is off until you accept `skill-prices`. You read it, Claude does not, and the skill starts as before.
- A new install keeps everything in `~/.setsuzoku`. A folder of an earlier version stays in use, so nothing has to move.
- Two new ways to install with one line: as a plugin of Claude Code and with Homebrew. We publish nothing on npm, so a package with this name there is not ours. [The README](README.md#install) has the lines. Each gives the program of the GitHub release, byte for byte, and none runs a script while it installs. The plugin brings the hooks; with `setsuzoku setup` beside it, only one of the two answers.
- A program for Linux on arm64. Most tools that we tested are x86-64 programs, and `setsuzoku unit add` now refuses a program for another processor. The ways that only call your own programs work there.
- `setsuzoku gain`: today and all time in a few lines, the best way and the one that did not help. `--json` is for programs, and `--line` is one short line for a status line.
- `setsuzoku unit add jq` and `setsuzoku table use` work without a path. They take the files that came with the program.
- `setsuzoku setup` in a program of Homebrew names the folder that stays after an upgrade.

## 0.2.0

- `blame`, our own way for `git blame`: commit, author and time stand once above their lines, and nothing is lost. On 33 real outputs it was 62% shorter ([the exam](flavors/EXAM.md)). Claude reads it as well as the plain output, and you may switch it on.
- `changes`, our own way for `git diff` and `git show`: the unchanged lines go, and sign and line number stand once in front of each block. On real outputs a typical `git diff` was 40% shorter and a typical `git show` 36%, with every changed line ([the exam](flavors/EXAM.md)). Claude reads both as well as the plain output, and you may switch them on.
- `changes` and `blame` now know that Claude Code cuts what is empty at the end of an output. Before, 8% to 9% of the real changes stayed as they were for that reason, and in one of four short forms empty lines or spaces at the end got lost ([the count](flavors/EXAM.md#after-the-exam-empty-lines-at-the-end-2026-12-26)).
- Pasted JSON can now become tables with nothing lost, by `flavors json`, for a text of 3,000 to 63,000 bytes. In our test with 60 files that nothing had used, whole jobs cost 8% less, a typical one 6% less. Where jq could take the same text, this way goes first.
- A map of your code is on for "what breaks when this changes?" and "how does this reach that?", once you add Graphify. In our test of this way whole jobs cost 14% less, and 109 of 120 answers were right against 96. "Who calls this?" stays off.
- `lists find`, our own way for the output of `find`: each folder once, with its names beside each other, and nothing lost. On 60 outputs of 20 projects it was 56% shorter for a typical project, with all 40,098 facts, where rtk kept 2,718 ([the exam](flavors/EXAM.md)). Claude reads it as well as the plain output, and you may switch it on.
- `lists ls`, our own way for `ls`, `ls -R` and `ls -l`: names beside each other, what repeats said once, and nothing lost. For a typical project `ls` was 27% shorter, `ls -R` 22% and `ls -l` 43% ([the exam](flavors/EXAM.md)). Claude reads it as well as the plain output, and you may switch it on.
- Claude has read the short forms of `lists`, `changes` and `blame` in [a test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md) with 20 projects and 420 pairs of answers. All seven commands kept the limit. The 5 wrong answers all came from the short form: 2 of 60 for `find`, 1 of 60 for `ls`, 2 of 60 for `git diff`. None of these ways is on by itself, because no saving in whole jobs is proven. `setsuzoku switch lists.find on` turns one on.
- Two short texts for the start of a session, for short replies and for less code, are in the repository only. Nobody has measured them, and no release carries them.
- A filter that can make the original again may now give as many letters as the original: names beside each other cost fewer tokens than names below each other.
- rtk for `wc -l` was on in 0.1.0 and is off now. The output is shorter and loses nothing. But in 140 whole jobs with rtk for all commands 125 were right, against 132 without it, and that does not exclude a loss. So today nothing is on for the output of a command.
- `setsuzoku claude` can start Claude Code with only Bash, Edit, Read and Write, when you say yes to what you give up. Whole jobs cost 29% less in total, and 13% less right after another session; 134 of 142 were right against 131. The other way, without four unused tools and with the built-in skills listed by name, stays off: 130 of 142 were right against 131.
- yek stays off for another reason. It had lost nothing, and our check was wrong. Whole jobs with it cost 99% more.
- The list of what was tested now names Serena, tokensave and ai-memory, each with the reason why Setsuzoku does not call it.
- New results took two ways off the list of those that are proven shorter on their command: `git grep` for `grep -rn`, and a short `ls -R`. Their win could be luck.

## 0.1.1

One repair. `setsuzoku removal --yes` could write the line `"hooks": null` into the settings of Claude Code: where there had been no setup, or when it ran a second time. Claude Code 2.1.355 then warns about that line at every start and waits for you to continue. It skips that line only, and the rest of your settings stays in effect. If the line is in your settings, delete it.

## 0.1.0

The first release, for Linux on an x86-64 processor.

AI coding agents pay for every line that they read. Many tools promise to make that text shorter. Setsuzoku calls one of them only where a test has shown that it helps; everywhere else your command runs as if nothing were installed.

### What it does today

- `setsuzoku paste` makes a text that you hand to an AI shorter.
- After `setsuzoku setup`, Claude Code reads the shorter output of a command where a tool is proven for it. Your own command still runs first, unchanged.
- `setsuzoku` without a word opens a screen: every way, whether it is on, what it leaves out, and its proof.
- `setsuzoku off` stops everything at once, and `setsuzoku removal --yes` takes the setup back byte for byte.

Nothing runs until you add a tool with `setsuzoku unit add` and take the table with `setsuzoku table use`.

### On

- jq, for JSON that you paste.
- rtk, for `wc -l`.

### Asks you first

Something is missing from the text afterwards, and in whole jobs the answers and the price were still no worse.

- A web page as plain text, or as Markdown by html-to-markdown, when you paste it or when your agent reads it.
- esbuild, for JavaScript that you paste.

### Off

- Ways that are shorter on their command and not yet proven on whole jobs, such as a short `git log` or `find` with short paths. `setsuzoku policy commands` turns them on.
- `flavors`, our own way for pasted JSON. On 17 real files it was 28% shorter than TOON and lost nothing ([the exam](flavors/EXAM.md)). It stays off until whole jobs with Claude have proven it.
- Ways that lost something, saved nothing or were not tested. `setsuzoku list` gives the reason for each.

### What it cannot do yet

- It runs only on Linux with an x86-64 processor. There is no version for macOS, Windows or ARM.
- With Claude Code it leaves a command with a pipe, a variable or a star alone.
- It does not shorten TypeScript.
- Its tests of whole jobs ask one question about one text. A longer talk was not measured.
- Reading from and writing to the clipboard was tried only with stand-ins.
- It is no sandbox: the tools run with your rights.
