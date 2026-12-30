---
title: "How it decides"
seoTitle: "How Setsuzoku decides what is on · Setsuzoku"
description: "Setsuzoku looks at one command, asks a local table whether a tool is proven for it and calls that tool unchanged. If not, nothing changes."
updated: "2026-12-29"
---

## In short

- The program is a wrapper. It looks at one command, asks a local table whether a tool is proven for it, and then calls that tool unchanged. In every other case nothing changes.
- The table is made by a program from one file of the benchmark, `best.json`. The rule for on and off is in the benchmark and nowhere else.
- A tool is a text file plus the unchanged original program. The table is a text file that only says on or off. Neither needs a new build.

- "Best in every case" is a claim that nobody can promise in advance. Our own checks show ways in which it fails. This page says what has to be measured before we may say it.

## Parts

| Part | Knows | Does not know |
| --- | --- | --- |
| Unit, `units/*.toml` | where a tool comes from, its hash, its licence, the exact call for each function | whether it is good |
| Table, `tables/today.tsv` | on or off for each function, with the test, the number of examples, the right answers and the reason ([its form](https://github.com/versatile-sh/setsuzoku/blob/main/spec/README.md#the-table)) | any command, path or address |
| Set, `tables/start.tsv` | the ways that one test measured together, and the name of that test | whether one of them is good alone |
| Plan | the functions that are on, installed and unchanged | anything else |
| `src/plan.rs` | how to read a plan and choose | files and processes |
| `src/run.rs` | how to start programs and hand on bytes, exit codes and signals | tables and tools |
| `src/category.rs` | what a person is doing when a way counts, in seven words | which tool is good |
| `src/evidence.rs` | how to turn `best.json` into a table | the rule for on and off |
| `src/claude.rs` | the hooks and the settings of Claude Code | everything about tools |
| `src/begin.rs` | what `setsuzoku start` shows, asks and adds | the name of any tool |
| `src/start.rs` | which built-in tools a start leaves out, and which ones the person named | everything else about Claude Code |
| `src/ledger.rs` | one line of sizes for each handled call, and how old lines are added up | texts, paths and command lines |
| `src/board.rs` | what the screen and the page show about each way | how either of them looks |
| `src/overview.rs` | the upper part of the page: every tool, its state and the command that changes it | how a call runs |
| `src/report.rs` | the lower part of the page: what the ledger counted | how a call runs |
| `src/map.rs` | how to make and keep [the map of a project](/docs/graphify) and how to hand it to Claude | which tool makes the map |

The table names functions such as `rtk.git-log`. A line counts only when the installed tool has the version and the hash that were measured. So a table can never bring in a program. The worst thing a wrong table can do is to switch on a function of a tool that you installed yourself.

Units, tables and plans live in `~/.setsuzoku`, or in `~/.local/share/setsuzoku` when an earlier version made that folder; `SETSUZOKU_HOME` names another one. The ledger of calls and its page live there too. Tables and plans are named by their SHA-256 and never change. A session of Claude Code gets the plan of the moment when it starts, and keeps it. "Back" points to the state before. "Off" is a file that every call looks for, so it counts at once, also in sessions that run.

## The form, and the forms that lost

| Way to plug in a tool | New build | Result |
| --- | --- | --- |
| **Text file, tool as its own process** | no | chosen: the tool stays the original program |
| One script for each tool, as asdf does | no | works too, but adds one more process and one more place for mistakes |
| WebAssembly | no | the tools are native programs or Node scripts, so they would have to change to run there |
| Shared library | no | the tools do not offer one that fits, and foreign code would run inside our process |
| Code inside our program | yes | every new tool needs a release from us |

| Way to change the choice | Result |
| --- | --- |
| **Local files named by their hash, and a pointer** | chosen: works offline, goes back in one step, and old sessions keep theirs |
| Table inside the program | every change needs a release |
| Service on a server | needs the network for a local question, and tells somebody what you run |
| Program that stays in memory | more to go wrong, and nothing here needs it |

Read for this on 24 December 2026: the page on shims of [mise](https://mise.jdx.dev/dev-tools/shims.html) (each call of a shim pays for the lookup again, so ours reads one small file), the plugin page of [asdf](https://asdf-vm.com/plugins/create.html), the provider specification of [OpenFeature](https://openfeature.dev/specification/sections/providers) (an error gives the default answer, as here), and [The Update Framework](https://theupdateframework.github.io/specification/latest/) 1.0.37 (for the part that comes later). We found no numbers for the start of WebAssembly programs and did not measure it.

## What the wrapper promises

1. **Nothing chosen means nothing changed.** The wrapper replaces itself with the original command (`execve`). The process number, the open files, the order of output and errors, the signals and the exit code are those of the command, because it is the command.
2. **A tool that answers gives its own bytes.** Output, errors and exit code are passed on as they came. Output and errors that go to two places can reach them in another order.
3. **A tool that fails was never there.** A wrong exit code, a crash, too much time or too much output throws away what the tool said, and the original runs. So a tool may stand in for a command only if its description says that the command reads and changes nothing.
4. **Broken means pass through.** A plan with one different byte, a tool file that changed, an unknown flag, two functions for one situation, a session that we did not see start: in each case the original runs.

A function for a command works in one of four ways. `instead`: the tool runs in place of the command. `filter`: the command runs, and the tool reads its output. `line`: a whole line of the shell ran in Claude Code, and the tool reads the line and everything that it printed. `session`: the tool speaks once, when a session starts.

A filter gets the output only if the command ended with exit code 0 and the output has the kind and size that were measured. If the command takes longer than two seconds, its output flows on unchanged. A text that is not shorter than the original is thrown away. Only a filter with a way back may give as many bytes: names beside each other have as many as names below each other, and fewer tokens.

Where the wrapper can be noticed, when it is used on a command line:

- If a tool fails, the user waits for the tool and then for the original.
- A filter gives the output at the end of the command and not bit by bit, for at most two seconds.
- When somebody sends a signal to the whole group of processes, a tool can get it twice. Signals from the terminal come once.
- A tool is started without the shell, so an alias or a shell function with the same name does not count.
- A line with a pipe, a variable or a star would need a whole shell. Such lines are left alone on a command line. In Claude Code a function of the way `line` can read what they printed, [as described below](https://github.com/versatile-sh/setsuzoku/blob/main/docs/DESIGN.md#one-step-of-a-joined-line-tried-and-rejected).
- The "kind of request" is not looked at, because no test measures it yet.
- A file that was changed on purpose without a trace in size, times and number is not noticed in a call. `list` and `renew` read the whole file and notice it.

**A change of the files is looked at once per session.** In a call only the size, the times and the number of a file are compared. When they differ, the original runs. The next session reads the files again, and goes on with the tool if every SHA-256 is as it was. So an update of a program on the computer, a move to a new computer or a restored backup switches nothing off for longer than the session that runs.

## The rule for on

**It is not here.** The benchmark asks eleven questions about each tool in each test, and writes the answers into `results/best.json`: on, off or won with a named loss, the first question that failed, and a sentence for people. Its exact rules have [the list](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/EXACT-RULES.md#when-a-tool-should-be-called). Two rules in two places would drift apart.

This program adds only what the benchmark cannot know:

- The hash of the installed tool must be the hash that was measured.
- A function counts only if its description names the test and the side.
- One command has one way. [Two policies](/docs/how-it-decides#two-policies) says which one.

What this means today stands in the tables of the [README](/docs/today) and of [the page with all results](https://github.com/versatile-sh/setsuzoku/blob/main/docs/TABLES.md). `tables/renew.sh PATH/ai-tool-bench/results` writes the table and all these pages again, with the pictures.

## Two policies

The benchmark says what is proven. How much proof is enough for a function to run is the choice of a person, so it is in this program.

| Policy | What is on |
| --- | --- |
| `proven`, the normal state | only what was also tested in whole jobs, without harm |
| `commands`, on request | also what the benchmark calls a `candidate`: proven shorter at the limit for all questions, no fact lost, no recorded loss in a whole job |

- **The benchmark keeps its words.** A candidate stays off in `best.json`, because that is what is proven. The table has a line `win` below it: the command, what runs in its place, and the change of the output.
- **The reason says both halves:** what the way wins on the command, and that nobody has proven an effect on a whole job. The most that a usual job can gain comes from `docs/whole-jobs.json` of the benchmark. When that file is missing, the sentence is left out.
- **One command has one way.** Under `commands` the shorter way runs if its program is there, and otherwise the next one. With the same saving, a way without a download goes first. The two savings come from one test, so they can be compared.
- **A better reason goes first.** A way that was also tested in whole jobs, a loss that you accepted and a switch by hand all count more than a win on the command. If two functions are on for such a reason and fit one command, neither runs.
- `policy` is a change like every other: it counts from the next session on, and `back` undoes it.

## Won with a named loss

`best.json` has a third state, `named_loss`. The benchmark gives it, by [its own rule](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/EXACT-RULES.md#won-with-a-named-loss): whole jobs were cheaper and as good, the single output leaves something out, and all of it has a name and a count. Here such a function is off. `table make` writes a second line for it, `loss`, with what is missing, the change of the price, the number of examples, the recorded jobs and the test. A way of our own can also be left to a person by the plan of its test (`ours-waits`, `person`), whatever the numbers are. When it made whole jobs cheaper and its unit names a `loss`, it asks in the same way.

The benchmark says what a program could not find again, and that can be hard to read: "1,417 of 1,998 clock times in one piece are missing". So a unit may say the same loss in plain words, with `loss`, and `{KIND}` in it stands for the count of one kind. For `log.pasted-log` the question says that 1,417 of 1,998 clock times, 387 of 1,013 name=value pairs, 66 of 244 paths and 14 of 129 network addresses are cut in the middle, and that Claude puts them together. When the benchmark names two or more kinds and the unit has no place for one of them, or a place stays empty, the words of the benchmark come back. A yes ends as soon as the words or a count change.

A yes is one line in the kept state: `accept`, the function, and the words of the loss. We looked at three forms:

| Form | Why, or why not |
| --- | --- |
| **`accept 'FUNCTION: LOSS'`, kept like every other choice** | chosen: `back`, `log` and running sessions work as for a switch, and there is one place for choices |
| A list in a file that the person edits | a second place for choices, and a change by hand has no entry in the log |
| `switch FUNCTION on` | too easy: one can say it without reading what is missing. So this is refused, and the answer shows the right line |

- **The words are the key.** The yes counts while the table says exactly the same loss. A new loss, another version of the tool or a lost proof ends it.
- **Another price does not end it.** The person said yes to the loss, and `update` shows the new state of every function that changed.
- **Two ways for one function** are both listed, the cheaper one first, each with its own loss. After a yes to one, a yes to the other is refused until the first is taken back.
- **Pasted text and commands are apart.** The recordings are about texts that a person pasted, so [`paste`](/docs/how-it-decides#text-that-a-person-hands-over) has ways of its own. For `cat FILE.html` the program still says only what was recorded.

## Text that a person hands over

`paste` makes one text shorter and gives it back to the person. It has its own functions, with `way = "paste"` in the unit, because the proof is another one.

- **Two ways for one kind of text.** When the test of a way also had another one beside it, and only the first is on there, the table says so in a line `over`. Both stay on, and `paste` asks the winner first. The other one takes only what the winner was not measured with. Two ways that no test compared are both left out.
- **The whole job decides.** `measured` names the recording in which somebody pasted such a text, and a side of it. The benchmark judges it in the list `pasted` of `best.json`, by [a rule of its own](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/EXACT-RULES.md#text-that-a-person-pastes). A line from another list proves nothing for `paste`, and a line from `pasted` nothing for a command.
- **It says what the text is, or leaves it alone.** The name of the file or `--as` decides. Without both, only what starts like a web page, reads as JSON or is plainly a log counts. JavaScript and plain text are never guessed. Nobody can check what a tool did to a plain text or a log, so such a function needs a way back to the original, and where bytes are compared, the last line break counts too.
- **A log has to look like one, whatever its name is.** At least 5 lines and 3 of 5 have hours, minutes and seconds within their first 60 bytes, and what stands before them comes again from line to line. A quote, a comma, a semicolon or a bracket before the time makes it a value of something else, unless it belongs to a field such as `time=` or `"ts":`. Pages, JSON, diffs, subtitles, lists of files and tables are refused by what gives them away. A log that is refused by mistake stays as it is and costs only the saving; a text that is taken by mistake would reach the agent in a form that no test measured. The program `log` itself takes any text with enough times, so this gate stands in `paste`. On the 24 logs of the test it said yes 24 times, and among 26,000 files of public projects and of ours it took no file that is no log.
- **A log asks first, although nothing is lost for a program.** The original comes back byte for byte, but Claude has to put many clock times together. The facts of the test of the single texts were chosen after the form was made, and whole clock times were added after its first result was read. **Still open:** a test on new logs, with the facts to look for fixed before it runs. It could earn "on by itself".
- **It is no part of a plan.** No command and no hook of Claude Code can reach such a function. `policy commands` does not turn one on either.
- **The original is the answer to every problem.** Too much time, a wrong exit code, words on standard error, not shorter: the text comes back byte for byte.
- **The clipboard is read back after writing.** If it does not hold the shorter text, the old one goes back in. Only plain text is asked for, so a page copied from a browser comes without its tags, and nothing happens to it. Wayland, X11, macOS and Windows have a call each. Three of them ran with stand-ins in a test, X11 not even that, and none with a real clipboard.

## Ways without a tool

Often a flag of the plain command saves as much as a tool. `git status -sb` prints what rtk prints. So the benchmark judges these ways too, by the same rule, in the list `plain` of `best.json`. Here they are units like any other, but without a download: `units/git-short.toml`, `units/wc-short.toml` and `units/html-text.toml` call the programs that are already there.

Three of them need care, because the plain change can lose something. Their call looks first, and in doubt your output stays:

| Way | What could get lost | What the call does |
| --- | --- | --- |
| `git grep -n --heading` for `grep -rn` | git leaves out files that it does not know, and repositories inside the folder | it searches these files too, and compares its lines with those of `grep`. It answers only when all of them are the same |
| `find FOLDER ... -printf "%P\n"` | with two starting folders nobody sees which one a file is in | it answers only for one starting folder |
| `ls -R` inside the folder | nothing | it goes into the folder first |
