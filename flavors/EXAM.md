# The exams

## Pages and JSON, 2026-12-24

Before a recording with Claude, a flavour must pass one test without a model. In the cases `html-to-markdown` and `toon-json` of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), every fact that the plain page or the plain JSON has must still be there, and the tokens must be at most those of the best tool. The plan was written before the run. One run of each case.

Two forms took part. They differ in pages only. Form A writes a common beginning of any link address once. Form B does so only for addresses without a host.

| Input | Side | Facts still there | Tokens (o200k) | Tokens (cl100k) |
|---|---|---|---|---|
| 63 documentation pages | plain HTML | 1,705 of 1,705 | 495,775 | 493,380 |
| | html-to-markdown 2.5.3 | 1,685 of 1,705 | 140,176 | 140,483 |
| | form A | 1,277 of 1,705 | 111,713 | 111,494 |
| | form B | 1,692 of 1,705 | 114,530 | 114,545 |
| 17 JSON files | plain JSON | 2,912 of 2,912 | 65,291 | 64,942 |
| | TOON 4.4.0 | 2,912 of 2,912 | 54,473 | 54,509 |
| | forms A and B, same output | 2,912 of 2,912 | 39,235 | 38,900 |

**Pages failed.** Both forms lose facts: form A 415 link addresses and 13 paragraph starts, form B 13 paragraph starts. The rule is that nothing may be missing, so it fails also where the other tool loses more and is longer. In 5 cases that were traced for form B, the page has two spaces and the short text has one. The other missing facts were not traced. No page code is in this package. These pages are practice from now on: a later try needs a new exam on pages that nobody has looked at.

**JSON passed**, and goes on as form A, to a recording with whole jobs.

One thing changed after the plan was written and before there was any number: a print for debugging was removed from both forms.

The programs of that run had both `page` and `json`. The program of this package has `json` only. It printed the same bytes as form A for the 17 files of the exam and for the 19 files of `corpus/corpus.tsv`.

## Lists and `git blame`, 2026-12-26

Four ways took part. For each group the plan, its limits and the SHA-256 of the program were written down first, and then there was one run. No model took part. Tokens are o200k. "Typical" is the geometric mean over the projects. rtk is version 1.4.0.

The limits: every fact is there, the way back gives the same bytes, and the saving is at least that of rtk and at least that of the short form that git or find has itself, where there is one.

| Input | Side | Typical | All tokens | What is still there |
|---|---|---|---|---|
| `git blame`, 33 outputs, 11 projects, 108,726 tokens | **`blame`** | **-59.1%** | **-61.8%** | commit, author, time, number and text of 2,745 of 2,745 lines |
| | `git blame -s` | -55.1% | -54.1% | no author and no time |
| | `git blame --date=short` | -23.1% | -22.7% | no time of day |
| | rtk | 0.0% | 0.0% | all, it changes nothing |
| `find`, 36 outputs, 13 projects | our try | -49.2% | -65.4% | 1,660 of 1,660 names and folders |
| | `find -printf %P` | -52.3% | -52.7% | the folder of the command is left out |
| | rtk | -60.9% | -75.0% | 797 of 1,660 |
| `grep -rn`, 10 outputs, 10 projects | our try | -28.3% | -39.4% | 496 of 496 files and lines |
| | `git grep --heading` | -39.6% | -40.4% | 496 of 496 |
| | rtk | -4.2% | -10.5% | 423 of 496 |
| `ls -la`, 25 outputs, 13 projects | our try | -61.4% | -66.6% | 4,910 of 4,910 names, sizes, modes, owners and times |
| | rtk | -69.8% | -72.7% | 772 of 4,910 |

**`git blame` passed.** Every one of the 33 outputs got shorter, the least by 25.8%. The first 40 lines of a busy file are the weak case: there `git blame -s` saves more (56.5% against 48.8%), because almost every line has another commit.

**The three lists failed.** They lost nothing, but each saved less than another way. Later that day a new program for them took an exam with another limit, [below](#lists-of-files-where-rtk-leaves-something-out-2026-12-26). One output of `ls -la` was left as it was, because a link in it ended with a line break and our way back got the columns wrong. With that repaired, after the exam, `ls -la` came to -65.1% and -69.4%, which is still less than rtk.

The projects for `git blame` are flask, click, cobra, viper, express, redux, jinja, attrs, zoxide, act and lazydocker, with their whole history at the commits that ai-tool-bench pins. The commands were chosen by a rule: `-L 1,40` and `-L 100,160` in the source file that most commits changed, and all of the source file that is nearest to 150 lines.

**Not proven here:** that Claude answers as well from the short form. [A recording](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md) later that day found that it does, within its limit. It is off all the same, because no saving in whole jobs is proven. `git blame` is also rare: in a count of 8,880 public agent sessions it stood in 48, and made 0.03% of the text that commands printed.

## `git diff`, `git show`, `git log` and failing tests, 2026-12-26

These are the commands where rtk 1.4.0 loses facts. The plans with their limits and the SHA-256 of the program were written down first. No model took part. Tokens are o200k. "Typical" is the geometric mean over the projects. The numbers of rtk are the published ones of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench) for the same outputs.

The inputs are the outputs of the published cases `rtk-git-diff`, `rtk-git-show` and `rtk-test-output`. Nobody looked at the git outputs while the program was made; practice had 15 other projects.

The limits for git: every fact is there, a second reader finds every changed line, no output is longer than the plain one, and a typical output is at least 10% shorter than with the best flag of git and not longer than with rtk.

| Input | Side | Typical | All tokens | Facts still there |
|---|---|---|---|---|
| `git diff`, 26 outputs, 13 projects, 59,045 tokens | **`changes`** | **-40.2%** | **-27.9%** | 2,400 of 2,400 |
| | `git diff -U0` | -21.8% | -13.5% | 2,400 of 2,400 |
| | `git diff -U1` | -13.1% | -8.4% | 2,400 of 2,400 |
| | rtk | -25.1% | -25.6% | 1,782 of 2,400 |
| `git show`, 13 outputs, 13 projects, 17,596 tokens | **`changes`** | **-36.2%** | **-28.1%** | 665 of 665 |
| | `git show -U0 --format` | -22.4% | -16.2% | 665 of 665 |
| | rtk | -48.7% | -38.8% | 351 of 665 |
| failing pytest, 39 reports, 10 forms, 11,062 tokens | our try, nothing lost | -6.7% | -4.5% | 230 of 230 |
| | our try, without the source above the failing line | -18.2% | -15.6% | 230 of 230 |
| | rtk | -49.3% | -58.1% | 197 of 230 |

**`git diff` passed.** Compared with `git diff -U0` a typical output is 23.5% shorter (95% interval 19.0% to 28.3%), and shorter in 13 of 13 projects. The least that one output got shorter is 9.8%. The second reader found all 4,247 changed lines of the exam. After the exam it also compared 141 diffs over whole projects with 279,198 changed lines: none was wrong, and one was left as it was because it is not UTF-8.

**`git show` missed one limit, and it is in the package all the same.** The limit that it missed is "not longer than with rtk": a typical output is 24.5% longer than that of rtk. Whoever made the program had added this limit to the plan before the run. The order for this work, also given before the run, asked for two things: every fact is kept, and the text is clearly shorter than that of the plain command. `git show` does both. rtk is shorter only because it drops 314 of the 665 facts. So whoever gave the order decided after the run, with the numbers known, that `git show` goes in. All other limits held: it is 17.8% shorter than the flags of git (95% interval 13.4% to 22.2%), in 13 of 13 projects, and the least that one output got shorter is 18.1%. It is off until a test with the model has read it.

**`git log` needs no program: a flag of git does it.** In practice the flag `--format="%h %an %as%n%B"` was shorter than our try (-38.3% against -34.6%), and in the published case it keeps 3,278 of 3,278 facts. For `--stat` the flag `--numstat` was shorter than our try, too.

**Failing tests have no program.** The form that loses nothing misses the limit of 10%. The other form reaches it, and Setsuzoku has no place for it: Claude Code does not let a hook change the output of a command that failed, and a pasted text needs a way back to the original. `pytest --tb=short` leaves out the same source when the agent asks for it at once.

The first run for git used the settings of the computer, so 3 of 39 plain outputs were not those of the published cases. The inputs were made again without settings, all 39 then had the published SHA-256, and the same program ran again. The numbers above are from that second run. In the first one the typical and total changes differ by at most 0.1 points, and the answers are the same. The program in this package is built from the source of the exam.

**Not proven:** that Claude works as well from the short form. A block has its sign only in front of its first line, and that is new to a model. Until a recording has shown it, both functions of `changes` are off.

## After the exam: empty lines at the end, 2026-12-26

Claude Code cuts what is empty at the end of an output, before a program reads it and again before Claude reads the result. The exam gave the programs the whole output, so it could not see two faults. A dry run with a played model showed them. Both programs were changed, and the numbers above are those of the program before.

This count has no limit that was written down first. It takes the last 200 commits of 21 public projects, the ones that ai-tool-bench chose for its test of these commands, and each `git diff` and `git show` of 1,000 to 30,000 bytes. Each program got the text without the empty end.

| Input | Stayed as it was, before | Now | Its last changed line was cut, before | Now | Shorter, before | Now |
|---|---:|---:|---:|---:|---:|---:|
| `git diff`, 2,979 outputs | 243 | 0 | 689 | 0 | -35.5% | -38.4% |
| `git show`, 3,142 outputs | 284 | 9 | 692 | 0 | -34.1% | -37.0% |
| `git blame`, 420 outputs | 1 | 0 | 0 | 0 | -66.9% | -67.0% |

- "Cut" means that the empty lines, or the spaces, at the end of the last changed line did not arrive.
- "Shorter" counts all o200k tokens together.
- The 9 have a line that looks like a mark of the short form.
- A second reader, which shares no code with `changes`, found each of the 657,686 changed lines with file, sign and number.
- The line `\ End of the change` stood in 1,526 of the 6,112 short forms. It costs 5 tokens there, and 0.1% of all of them together.

## Lists of files where rtk leaves something out, 2026-12-26

**A new limit, and why.** [An earlier exam](#lists-and-git-blame-2026-12-26) on the same day asked that each way saves at least as much as rtk 1.4.0 and at least as much as a flag of the command itself. All three lists failed: `find` saved 49.2% against 60.9% for rtk, `grep -rn` 28.3% against 39.6% for `git grep --heading`, and `ls -la` 61.4% against 69.8% for rtk. But rtk kept only 797 of 1,660 facts of `find` there, and 772 of 4,910 of `ls -la`, and ours kept all. A text that leaves out most of the answer is easily shorter. So the new limit asks for the better result where rtk loses something, and compares the length with the plain command.

**The limits, written down with the SHA-256 of the program before the first run:**

1. The way back gives the same bytes for each output, every fact stands in the short text, and no output has more tokens than the plain one.
2. The whole 95% interval of the typical change is below -10%, and at most one project does not get shorter.
3. Against a flag of the command that keeps every fact, the whole interval is below -5%. If not, the flag is the answer and there is no program.
4. rtk leaves facts out in at least one of these outputs.

**The projects** are 20 that no earlier try for lists used: acorn, act, alacritty, code-server, dive, ejs, expr, frp, go, koa, luxon, manim, markdown-it, mustache, python, redux, semver, toml, undici and youtube-dl, at the commits that ai-tool-bench pins. A program chose the commands by counting files, the same way for each project. Tokens are o200k. "Typical" is the geometric mean over the projects, with its 95% interval.

| Input | Side | Typical | All tokens | Facts still there |
|---|---|---|---|---|
| `find`, 60 outputs, 585,235 tokens | **`lists find`** | **-55.6%** (-59.9 to -51.0) | **-61.2%** | 40,098 of 40,098 |
| | `find -printf %P` | -26.1% (-29.9 to -22.1) | -12.5% | all, with the folder of the command |
| | rtk | -86.2% (-93.0 to -72.8) | -98.0% | 2,718 of 40,098 |
| `ls`, 40 outputs, 21,755 tokens | **`lists ls`** | **-26.6%** (-29.7 to -23.4) | **-21.5%** | 4,605 of 4,605 |
| | `ls -x -w 0` | -2.5% (-3.4 to -1.6) | -1.0% | 4,604 of 4,605 |
| | rtk | -27.7% (-44.0 to -6.8) | -78.5% | 1,059 of 4,605 |
| `ls -R`, 20 outputs, 160,612 tokens | **`lists ls`** | **-21.9%** (-23.7 to -20.0) | **-17.5%** | 21,503 of 21,503 |
| | `ls -R -x -w 0` | -1.0% (-1.6 to -0.4) | -0.5% | 21,499 of 21,503 |
| | rtk | -85.8% (-93.5 to -68.8) | -97.6% | 912 of 21,503 |
| `ls -l`, 60 outputs, 222,281 tokens | **`lists ls`** | **-43.2%** (-44.3 to -42.0) | **-46.9%** | 26,358 of 26,358 |
| | rtk | -76.2% (-84.4 to -63.8) | -91.8% | 1,822 of 26,358 |
| `grep`, 119 outputs, 2,593,602 tokens | our try | -34.5% (-39.4 to -29.1) | -41.4% | 98,746 of 98,746 |
| | `git grep --no-index -n --heading` | -26.6% (-30.3 to -22.8) | -38.7% | 98,746 of 98,746 |
| | rtk | -52.8% (-67.8 to -30.9) | -87.7% | 14,262 of 98,746 |

**`find` passed.** Each project got shorter. Against the flag it saves another 39.9% (-44.7 to -34.7).

**`ls`, `ls -R` and `ls -l` passed.** Each project got shorter. Against the flag `ls` saves another 24.7% (-27.6 to -21.7) and `ls -R` another 21.1% (-22.8 to -19.4). There is no flag beside `ls -l`, because each one that shortens it leaves something out. In a checkout all files have the same time, and that flatters ours: 68.9% shorter. So the table has the same lists with another time for each file, the hardest case. Three outputs of `ls` stayed as they were.

**`grep` failed, and no code of it is in this package.** Against the flag it saved another 10.7%, but the interval goes from -16.2 to -4.8, and the limit was -5. Where rtk loses something it is only 3.9%. So the answer for `grep` is the flag `--heading` of `git grep`, which needs no program.

Four outputs of more than 2 MB were left out: three searches in go and one in undici. After the run the program that counts the facts was repaired, because it read some file names with `-2023-` in them and some targets of links wrongly. The program under test, its outputs and all lengths stayed the same.

**On 50 outputs of `ls` from public agent sessions,** which earlier tries had seen, the long lists were 63.6% shorter for a typical project. Of 8 plain ones 6 stayed as they were, because they were no plain list of names or could not get shorter.

**Not proven here:** that Claude answers as well from the short form. [A recording](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md) later that day found that it does, within its limit. It is off all the same, because no saving in whole jobs is proven. In a sample of 1,000 public agent sessions, lines that begin with `find` made 2.3% of the text that tools printed, in 508 sessions, and lines that begin with `ls` another 2.3%, in 734 sessions.

## After the test with Claude: whole paths and last line numbers, 2026-12-28

[The test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md) had 5 wrong answers in 420 that came from the short form. Two forms changed after it. The numbers of the exams above are those of the programs before.

- `lists find` no longer says the starting folder once at the top. Every line has the whole path.
- `changes` writes `FIRST-LAST` in front of a block of more than one line.
- `lists ls` did not change. One answer counted the names that end in `.json` and found 26 of 27. A count of all names at the start does not answer that question, and it would cost 63 tokens more on 4,436 in 21 outputs.

This count has no limit that was written down first. It runs the commands of the test, at its pinned commits, in 21 public projects, and two more `find` commands in each. Tokens are o200k. "Typical" is the geometric mean over the outputs.

| Command, 21 outputs each | Plain tokens | Short before | Short now | Typical before | Typical now |
|---|---:|---:|---:|---:|---:|
| `find` of the test | 45,672 | 20,254 | 22,895 | -59.6% | -52.8% |
| `find . -type f` | 1,643,663 | 782,032 | 802,361 | -53.7% | -52.3% |
| `find . -name '*.json'` | 133,712 | 69,147 | 71,525 | -43.7% | -41.3% |
| `git diff` | 65,674 | 42,553 | 43,175 | -35.1% | -34.2% |
| `git show` | 60,350 | 37,805 | 38,225 | -39.2% | -38.5% |

- `lists find --back` made the same bytes again for every output that got shorter, and each of 103,900 paths was found in the short form.
- A second reader found each of the 6,167 changed lines of `git diff` and `git show` with file, sign and number, and every last line number was right.
- 2 of the 21 outputs of `find . -name '*.json'` stayed as they were, before and now.
- A list where no folder comes twice in a row now stays as it is. Before, it could still save the starting folder.
- **Not proven:** that Claude answers these questions rightly from the new forms. The statement "Claude reads it as well" was measured on the programs before, so it no longer stands for `lists find`, `changes diff` and `changes show`, and not for `lists ls`, which stands in the same program as `lists find`. `ls -R` still says its starting folder once at the top.

Later that day [a second test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-again-result/README.md) asked about the new forms in 34 other public projects. `find`, `ls`, `git diff` and `git show` each kept its limit, so the statement stands again, for exactly the tested programs. It says nothing about the price of a job.

## Search, history, paths and lines of several commands, 2026-12-28

Six new programs: `search`, `history`, `paths`, `status`, `counts` and `joined`. No model took part. There was no limit for the length this time, only these three for the rest: every output comes back byte for byte, no fact is missing, and no text of a file is taken for a hit, a path or a commit. The SHA-256 of each program was written down before the run.

**One exam failed first.** On 28 other projects `joined` made one mistake in 3,480 lines: a line of `wc -l` stood right below the last line of a commit message, had as many spaces in front, and became part of the message. The bytes came back, but a reader would have taken it for a word of the author. So the program was changed, it got a test, and the exam was made again on new projects. The numbers below are from that second exam only.

**The projects** are 26 public ones that nobody had used for the design, [with their commits](corpus/lines.tsv), and one of ours with names that mislead: spaces, Unicode, colons, digits, a line break, a quote, files with CRLF, a binary file and commit messages that look like commits. A few files in each were changed and added, so that `git status` and `git diff` have something to say. A program chose the commands by a fixed rule, before any short form was made. Each output has 200 to 30,000 bytes and lost the empty space at its end, as Claude Code does it.

rtk is version 1.4.0, in a container without network, and got each line as its own hook rewrites it. Tokens are o200k. **That is not the count of Claude.** "Typical" is the geometric mean over the projects with its 95% interval. A fact is a name, an id, a number or a line of text. For rtk it counts as lost when it does not stand in the text that rtk printed; rtk often says how to get the rest.

| Command | Outputs | Tokens | rtk: all tokens | rtk: facts lost | Ours: all characters | Ours: all tokens | Ours: typical | Ours: facts lost |
|---|---:|---:|---:|---:|---:|---:|---|---:|
| `grep` | 106 | 71,393 | -10.0% | 300 of 2,829 | -17.2% | **-19.5%** | -16.8% (-18.7 to -15.1) | 0 |
| `git grep` | 81 | 84,422 | 0.0% | 0 of 2,945 | -23.2% | **-23.3%** | -22.9% (-26.2 to -19.6) | 0 |
| `rg` | 54 | 33,432 | -3.4% | 55 of 1,473 | -19.9% | **-21.3%** | -16.9% (-19.5 to -14.2) | 0 |
| `git log` | 54 | 50,578 | -66.9% | 558 of 1,821 | -12.6% | **-11.3%** | -12.2% (-13.5 to -11.1) | 0 |
| `git log --stat` | 54 | 37,660 | 0.0% | 0 of 1,408 | -10.1% | **-8.1%** | -8.8% (-9.8 to -7.9) | 0 |
| `git ls-files` | 50 | 63,663 | 0.0% | 0 of 5,114 | -40.0% | **-48.7%** | -42.1% (-46.3 to -37.6) | 0 |
| `grep -l`, `git diff --name-only` | 73 | 20,767 | -4.1% | 0 of 2,048 | -30.9% | **-39.5%** | -32.3% (-35.4 to -29.1) | 0 |
| `git status --short` | 25 | 4,073 | 0.0% | 0 of 384 | -33.7% | **-38.2%** | -36.1% (-39.5 to -32.6) | 0 |
| `wc -l` | 50 | 5,002 | -18.3% | 3 of 849 | -7.3% | **-17.1%** | -17.7% (-18.8 to -16.4) | 0 |
| lines of several commands | 216 | 194,913 | -18.6% | 771 of 5,688 | -11.6% | **-13.4%** | -18.2% (-20.6 to -15.8) | 0 |

- **Nothing was lost.** Each of the 763 outputs came back byte for byte, and no output had more tokens than before. 707 got shorter and 56 stayed as they were, most of them because no two lines in a row had the same path.
- **rtk is shorter for `git log`, `wc -l` and lines of several commands,** and there it leaves something out. It leaves `git grep`, `git ls-files`, `git log --stat` and a short `git status` as they are.
- **For some lists a flag does more.** `git log --format="%h %an %as%n%B"` is shorter than `history`, but has to be written before the command runs and leaves out the address and the hour.
- `git status` in its long form stays as it is. All that could go are the hints of git, and then a reader would no longer see them.
- The older forms were measured on the same projects with 223 more outputs: `find` -47.5%, `ls` -16.6%, `ls -l` -61.7%, `git diff` -50.9%, `git show` -29.0% and `git blame` -68.9% of all tokens.
- In lines of several commands `git diff` and `git show` get only a shorter head for each file. The unchanged lines stay, because every byte has to come back.

**Is a text of a file ever taken for something else?** For this count the origin of every line has to be known, so a program joined two to five commands and also ran each of them alone. In 5,077 lines on these 27 projects and 2,724 on the 29 of the first exam, 5,437 had source text from `cat`, `sed`, `head`, `tail` or a search in one file, and 3,132 of them printed a file in which a real output of `grep`, `git log`, `git ls-files`, `ls -l` or `git blame` was kept, the hardest case. **No part was taken wrongly in any of them.** A line that Claude writes can still hold something that nobody has thought of; then the bytes come back all the same.

**On recorded lines of public sessions,** which were the practice for `joined`, 3,953 outputs of 91 projects were tried again. 1,659 got shorter, and all printed text together got 6.3% shorter. On those that changed it was 13.4% of the tokens. This is practice and no proof.

**The time** of the whole hook, with all programs on, was 2.5 ms for a typical output and 7.1 ms at most for 95 of 100, against 0.8 ms and 2.1 ms with nothing on. That is one computer with Linux, with the files in memory.

**Not proven:** that Claude answers as well from any of these forms, and that a whole job costs less. No test has asked. All six are off.

## Logs, 2026-12-29

One new program: `log`. No model took part. The plan and the SHA-256 of the program were written down first, then there was one run on logs that nobody had looked at:

- **96 pasted logs**, one each from 96 people, out of 199,307 requests in [AgentLogs](https://huggingface.co/datasets/risenlab/agentlogs) (CC BY 4.0). Another 100 from other people served for the design.
- **35 log files** of five public repositories, chosen by a rule, [with their commits](corpus/logs.tsv).

The rival is [logzip](https://pypi.org/project/logzip/) 2.2.0 in a container without network, with its own explanation at the top. Tokens are o200k. **That is not the count of Claude.** "Typical" is the geometric mean. A log that a tool would make longer counts as it was.

| Logs | Side | Typical | All tokens |
|---|---|---:|---:|
| 96 pasted, 381,937 tokens | **`log`** | **-32.0%** | **-31.5%** |
| | `log --milliseconds` | -35.6% | -35.0% |
| | logzip, two passes, does not come back the same | -24.0% | -30.4% |
| | logzip `--lossless`, the original where it does not come back the same | -10.5% | -13.9% |
| 35 files, 753,269 tokens | **`log`** | **-23.8%** | **-28.9%** |
| | logzip, two passes, does not come back the same | -29.1% | -33.1% |
| | logzip `--lossless`, the original where it does not come back the same | -17.8% | -9.0% |

- **Every log came back byte for byte.** 113 of 131 got shorter and 18 stayed as they were, most of them because too few lines have a time.
- **One limit was missed.** The plan asked for less than logzip in its best mode. That held for the pasted logs and not for the files. The lines with "the original where it does not come back the same" were added after the run.
- **`logzip --lossless` did not give the same bytes back for 43 of the 131 logs.** For most it is line ends and colour codes. For 27 of the 279 logs of design and exam it is other characters too.
- **A second reader,** written from the first line of the answer and knowledge of how a time looks, got the same bytes for 112 of the 113. The other one is a log with times like `22:15:35:11`, where `log` took `15:35:11` for the time. The way back was right there, but the short form read badly.
- **That was repaired after the exam,** and four numbers with colons are no time any more. The logs of the exam did not change. Tried again on all 131, the program gives the same length as before for each of them except this one, which now stays as it was. So 112 get shorter, and the 35 files together lose 28.1% of their tokens where the table says 28.9%. The table shows the program before the repair.
- `rtk log` makes a summary: 92.9% fewer tokens for the pasted logs, and most lines are gone.
- **The time** of one call was 1.0 ms for a typical log and 8.5 ms at most.

**Not proven by this exam:** that Claude answers as well from this form, and that a whole job costs less. [A later test](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/work-pasted-log.md) asked Claude about 24 other logs: whole jobs cost 11% less, and as many answers were right.
