<a id="design"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-design-dark.svg">
  <img src="assets/section-design-design-light.svg" alt="Design" width="100%">
</picture>

State: 24 December 2026.

<a id="in-short"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-in-short-dark.svg">
  <img src="assets/section-design-in-short-light.svg" alt="In short" width="100%">
</picture>

- The program is a wrapper. It looks at one command, asks a local table whether a tool is proven for it, and then calls that tool unchanged. In every other case nothing changes.
- The table is made by a program from one file of the benchmark, `best.json`. The rule for on and off is in the benchmark and nowhere else.
- A tool is a text file plus the unchanged original program. The table is a text file that only says on or off. Neither needs a new build.
- <!-- made: today -->Today the table switches on 4 (`flavors.json`, `graphify.how-reaches`, `graphify.what-breaks`, `jq.pasted-json`) of 59 functions. 6 more are proven shorter on their command and wait for whole jobs or for `policy commands`. 7 made whole jobs cheaper, leave something out and wait for a yes.<!-- /made --> `table today` writes these numbers, and a test compares them with this page.
- "Best in every case" is a claim that nobody can promise in advance. Our own checks show ways in which it fails. This page says what has to be measured before we may say it.

<a id="parts"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-parts-dark.svg">
  <img src="assets/section-design-parts-light.svg" alt="Parts" width="100%">
</picture>

| Part | Knows | Does not know |
| --- | --- | --- |
| Unit, `units/*.toml` | where a tool comes from, its hash, its licence, the exact call for each function | whether it is good |
| Table, `tables/today.tsv` | on or off for each function, with the test, the number of examples, the right answers and the reason ([its form](../spec/README.md#the-table)) | any command, path or address |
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
| `src/map.rs` | how to make and keep [the map of a project](GRAPHIFY.md) and how to hand it to Claude | which tool makes the map |

The table names functions such as `rtk.git-log`. A line counts only when the installed tool has the version and the hash that were measured. So a table can never bring in a program. The worst thing a wrong table can do is to switch on a function of a tool that you installed yourself.

Units, tables and plans live in `~/.setsuzoku`, or in `~/.local/share/setsuzoku` when an earlier version made that folder; `SETSUZOKU_HOME` names another one. The ledger of calls and its page live there too. Tables and plans are named by their SHA-256 and never change. A session of Claude Code gets the plan of the moment when it starts, and keeps it. "Back" points to the state before. "Off" is a file that every call looks for, so it counts at once, also in sessions that run.

<a id="the-form-and-the-forms-that-lost"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-the-form-and-the-forms-that-lost-dark.svg">
  <img src="assets/section-design-the-form-and-the-forms-that-lost-light.svg" alt="The form, and the forms that lost" width="100%">
</picture>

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

<a id="what-the-wrapper-promises"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-what-the-wrapper-promises-dark.svg">
  <img src="assets/section-design-what-the-wrapper-promises-light.svg" alt="What the wrapper promises" width="100%">
</picture>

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
- A line with a pipe, a variable or a star would need a whole shell. Such lines are left alone on a command line. In Claude Code a function of the way `line` can read what they printed, [as described below](#one-step-of-a-joined-line-tried-and-rejected).
- The "kind of request" is not looked at, because no test measures it yet.
- A file that was changed on purpose without a trace in size, times and number is not noticed in a call. `list` and `renew` read the whole file and notice it.

**A change of the files is looked at once per session.** In a call only the size, the times and the number of a file are compared. When they differ, the original runs. The next session reads the files again, and goes on with the tool if every SHA-256 is as it was. So an update of a program on the computer, a move to a new computer or a restored backup switches nothing off for longer than the session that runs.

<a id="claude-code"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-claude-code-dark.svg">
  <img src="assets/section-design-claude-code-light.svg" alt="Claude Code" width="100%">
</picture>

The setup writes two hooks into the settings: one at the start of a session, one **after** each Bash command. It shows the change first. Taking it back gives the old bytes back. If somebody changed the file since, only our hooks go away. A tool with a map of the project needs no hook of its own: at the start of a session Claude reads when to ask it. [The page about Graphify](GRAPHIFY.md) says more.

The command of the agent always runs first, untouched, under the rules of the user. Then the hook looks at it. If a function is on for this command, the tool runs, and Claude reads the shorter text in place of the original (`updatedToolOutput`). So:

- **No new question can come up, and no rule is passed by.** Claude Code judges the original command, because nothing changed it. A forbidden command never runs, and then the hook is not called.
- **The original is always there.** If the tool fails, takes too long, writes an error or gives a text that is not shorter, the original output stays.
- A function of the kind `instead` runs the work a second time, inside the tool. That is allowed only for commands that read and change nothing. A command that took more than one second is left alone. A `filter` reads what is there already, so the output of a test run of ten minutes can become shorter too.
- The tool and its way back together get five seconds after a command. Then the original stays.
- A filter that reads the file itself first checks that the file still holds what the command printed.
- An output that is cut, stored in a file, stopped, an image, or that carries a field we do not know stays as it is.
- The tool runs as a hook. If the user has Bash in a sandbox, the hook is outside of it, like every hook.

**The output of a command that failed cannot become shorter.** After another exit code than 0 Claude Code calls a different hook, `PostToolUseFailure`. We tried it on 24 December 2026 with the real Claude Code 2.1.355 and a played model, in a container without a network. A small program printed two lines and ended with 0 or with 1. After each command a hook gave back a shorter output, once as an object and once as plain text. After exit code 0 Claude read the short form. After exit code 1 it read `Exit code 1` and the two original lines, in both cases. So a way for the output of tests can help with a run that passed, and with a text that a person hands to `paste`. A failing run comes through unchanged. Changing the command first would get around it, and the next paragraph says why we do not do that.

The first form of this program changed the command before it ran. It lost for a reason that we measured: a changed command is judged anew. `wc -l text` needs no permission in the normal mode, and the same command behind a wrapper does. And with `--disallowedTools "Bash(wc:*)"` the changed `wc` ran, although the user had forbidden it. That form could help only users who allow every command, and it had to guess the rules of the others.

`bench/all-tools.sh` installs every tool that we describe and gives Claude Code 26 commands. All 26 have to come through byte for byte, because a session can reach only what is on, and today nothing is on for a command. With the table of 0.1.0 the 2 with `wc -l` came back from `rtk`, and the other 24 came through.

`bench/claude.sh` checks all of this with the real program (2.1.355, in a container without network, with a scripted model, so no model was asked). It also shows:

- **Built-in tools can only be left out at the start.** A hook cannot do it (tried with Claude Code 2.1.355). So there is a command of its own, `setsuzoku claude`, and nobody has to use it. It puts one or two words before the words of the person: `--disallowedTools=...` or `--tools=...`, and `--settings=...` to list built-in skills by name. When a way is on and something of it cannot be done, one line on the screen says so and why, for example "nothing is left out, because you chose --settings". It never starts in the usual way without a word. We tried this with Claude Code 2.1.355 and a model that is only played:
  - As one word with `=` it never swallows the request that comes next. It adds up with `--disallowedTools` and with the settings of the person.
  - A second `--tools` adds up too, so the person would get more tools than asked for. So nothing is added when the person gives `--tools`. The same with `--settings`, `--agent` and `--agents`, because the file behind them may ask for a tool.
  - A skill that is listed by name can still be called, by the person and by Claude. Only its description is gone.
  - What the person says about a skill wins. The setting adds up with the settings files, skill by skill. So a skill that a settings file names is left out of ours, and also one with the same name as a skill or a command of the person. When one of these files cannot be read, no skill is touched.
  - `claude mcp list`, `claude --version` and five other commands answer the same with it.
  - A name that Claude Code does not know changes nothing, so a new version cannot break the start.
  - **Fewer tools can make the start longer.** Without `Skill` alone, `Workflow` brings its whole guide. When `ToolSearch` goes, every tool that waited for it is described at once, so naming seven tools to leave out saved almost nothing. Naming the four that stay does it. So `bench/claude.sh` counts the first request for both ways and fails when it is not shorter.
- The beginning of the talk (system text and tools) is the same with and without the setup, so the setup does not disturb the stored beginning that makes later requests cheaper.
- A new table in the middle of a session changes nothing in that session.
- After `cd`, the tool works in the new folder.

<a id="is-one-wrapper-best-in-every-case"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-is-one-wrapper-best-in-every-case-dark.svg">
  <img src="assets/section-design-is-one-wrapper-best-in-every-case-light.svg" alt="Is one wrapper &quot;best in every case&quot;?" width="100%">
</picture>

The idea: if we know the best tool for each thing, a wrapper that picks it must win everywhere. Four things stand against it.

**1. Choosing and proving on the same jobs.** The best of many tools looks good by luck. `examples/claims.rs` plays this with tools that do nothing at all, on 9 libraries, with costs that differ by about 25% from one library to the next (an assumption):

| Useless tools | The best one seems to change cost by | The same tool on 9 new libraries | At least one passes a 5% test |
| ---: | ---: | ---: | ---: |
| 1 | 0% | 0% | 5% |
| 3 | -7% | 0% | 14% |
| 8 | -11% | 0% | 34% |
| 23 | -15% | 0% | 69% |

With 23 functions, a win of 15% can be nothing. In our published results on output size the danger is small, because the tools differ much there. We chose the smallest output in one half of the examples and looked at the other half: the number moved by at most two points, but in up to 24% of the cuts the other half would have chosen another way. For the cost of whole jobs we expect smaller differences and more luck. So **the test has to be stricter the more functions there are.** The benchmark corrects for the number of functions that it tests at once.

**2. Tools disturb each other.** We chained real tools on real files (`bench/together.sh`):

| Together | Result |
| --- | --- |
| difftastic and rtk on one `git diff` | only the word `Changes:` and exit code 0. The whole change is gone, and nothing says so |
| toon, then `jq -c` | `jq` stops with an error |
| esbuild, then the outline of ast-grep | 953 bytes in place of 145 |
| `jq -c`, then toon | the same size as toon alone |

So two gains do not add up, and a pair can lose everything without an error. The wrapper uses at most one tool for one situation, and one tool at the start of a session. A tool for the start of a session and one for commands can still meet; that pair needs its own test.

**3. The stored beginning.** A change of the beginning of the talk makes the provider of the model read it again at full price. We checked that the setup does not change it. Text from a tool at the start of a session comes after it, and costs what its own words cost.

**4. The wrapper costs time.** Every Bash command pays for the hook, also when nothing is chosen. Numbers are below.

And there is a limit that no test removes: "every case" has no end. The most we could ever say is "not worse than each single tool in each kind of job that we measured, within a margin".

<a id="the-rule-for-on"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-the-rule-for-on-dark.svg">
  <img src="assets/section-design-the-rule-for-on-light.svg" alt="The rule for &quot;on&quot;" width="100%">
</picture>

**It is not here.** The benchmark asks eleven questions about each tool in each test, and writes the answers into `results/best.json`: on, off or won with a named loss, the first question that failed, and a sentence for people. Its exact rules have [the list](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/EXACT-RULES.md#when-a-tool-should-be-called). Two rules in two places would drift apart.

This program adds only what the benchmark cannot know:

- The hash of the installed tool must be the hash that was measured.
- A function counts only if its description names the test and the side.
- One command has one way. [Two policies](#two-policies) says which one.

What this means today stands in the tables of the [README](../README.md#what-is-on-today) and of [the page with all results](TABLES.md). `tables/renew.sh PATH/ai-tool-bench/results` writes the table and all these pages again, with the pictures.

The added time is not measured yet, so no row says anything about it.

<a id="two-policies"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-two-policies-dark.svg">
  <img src="assets/section-design-two-policies-light.svg" alt="Two policies" width="100%">
</picture>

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

**The set of `setsuzoku start` is a third reason to be on.** One test, `overall-usual-start`, had 17 ways on together, and whole jobs cost 11% less. Four of them are proven by themselves, and two leave something out and ask. The other eleven are on because the whole set was measured together: Claude reads them as well as the plain output, and no saving is proven for any of them alone. So the table keeps them off, `list` and the page say why they are on, and only `start` turns them on.

- **The set is one file,** `tables/start.tsv`, with the name of the test. `tables/start.mjs` writes it from the script that the test froze, and a copy of that script lies in `tests/measured/`. A test compares the two. Another test fails when the table says that a way of the set loses something and `start` does not show it.
- **The program names no way.** What is proven, what asks and what is left out comes from the table. The offers beside the set are the ways that won with a named loss, the cheapest one for each kind of text that the set does not handle.
- **It enters one change before the first download.** So `back` takes the whole start back, also after a download that failed. It also removes the tools that this start added, and keeps those that were there before. After that, `start` without a terminal changes nothing until somebody says `--yes`.
- **A choice of yours goes first:** a switch by hand, a tool that you removed, and a way that is on for the same command. A way of the set also ends when a new table gives it another reason than "Claude reads it as well".
- **Its module is `begin.rs`,** because `start.rs` was already the start of Claude Code for `setsuzoku claude`.

<a id="won-with-a-named-loss"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-won-with-a-named-loss-dark.svg">
  <img src="assets/section-design-won-with-a-named-loss-light.svg" alt="Won with a named loss" width="100%">
</picture>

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
- **Pasted text and commands are apart.** The recordings are about texts that a person pasted, so [`paste`](#text-that-a-person-hands-over) has ways of its own. For `cat FILE.html` the program still says only what was recorded.

<a id="text-that-a-person-hands-over"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-text-that-a-person-hands-over-dark.svg">
  <img src="assets/section-design-text-that-a-person-hands-over-light.svg" alt="Text that a person hands over" width="100%">
</picture>

`paste` makes one text shorter and gives it back to the person. It has its own functions, with `way = "paste"` in the unit, because the proof is another one.

- **Two ways for one kind of text.** When the test of a way also had another one beside it, and only the first is on there, the table says so in a line `over`. Both stay on, and `paste` asks the winner first. The other one takes only what the winner was not measured with. Two ways that no test compared are both left out.
- **The whole job decides.** `measured` names the recording in which somebody pasted such a text, and a side of it. The benchmark judges it in the list `pasted` of `best.json`, by [a rule of its own](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/EXACT-RULES.md#text-that-a-person-pastes). A line from another list proves nothing for `paste`, and a line from `pasted` nothing for a command.
- **It says what the text is, or leaves it alone.** The name of the file or `--as` decides. Without both, only what starts like a web page, reads as JSON or is plainly a log counts. JavaScript and plain text are never guessed. Nobody can check what a tool did to a plain text or a log, so such a function needs a way back to the original, and where bytes are compared, the last line break counts too.
- **A log has to look like one, whatever its name is.** At least 5 lines and 3 of 5 have hours, minutes and seconds within their first 60 bytes, and what stands before them comes again from line to line. A quote, a comma, a semicolon or a bracket before the time makes it a value of something else, unless it belongs to a field such as `time=` or `"ts":`. Pages, JSON, diffs, subtitles, lists of files and tables are refused by what gives them away. A log that is refused by mistake stays as it is and costs only the saving; a text that is taken by mistake would reach the agent in a form that no test measured. The program `log` itself takes any text with enough times, so this gate stands in `paste`. On the 24 logs of the test it said yes 24 times, and among 26,000 files of public projects and of ours it took no file that is no log.
- **A log asks first, although nothing is lost for a program.** The original comes back byte for byte, but Claude has to put many clock times together. The facts of the test of the single texts were chosen after the form was made, and whole clock times were added after its first result was read. **Still open:** a test on new logs, with the facts to look for fixed before it runs. It could earn "on by itself".
- **It is no part of a plan.** No command and no hook of Claude Code can reach such a function. `policy commands` does not turn one on either.
- **The original is the answer to every problem.** Too much time, a wrong exit code, words on standard error, not shorter: the text comes back byte for byte.
- **The clipboard is read back after writing.** If it does not hold the shorter text, the old one goes back in. Only plain text is asked for, so a page copied from a browser comes without its tags, and nothing happens to it. Wayland, X11, macOS and Windows have a call each. Three of them ran with stand-ins in a test, X11 not even that, and none with a real clipboard.

<a id="ways-without-a-tool"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-ways-without-a-tool-dark.svg">
  <img src="assets/section-design-ways-without-a-tool-light.svg" alt="Ways without a tool" width="100%">
</picture>

Often a flag of the plain command saves as much as a tool. `git status -sb` prints what rtk prints. So the benchmark judges these ways too, by the same rule, in the list `plain` of `best.json`. Here they are units like any other, but without a download: `units/git-short.toml`, `units/wc-short.toml` and `units/html-text.toml` call the programs that are already there.

Three of them need care, because the plain change can lose something. Their call looks first, and in doubt your output stays:

| Way | What could get lost | What the call does |
| --- | --- | --- |
| `git grep -n --heading` for `grep -rn` | git leaves out files that it does not know, and repositories inside the folder | it searches these files too, and compares its lines with those of `grep`. It answers only when all of them are the same |
| `find FOLDER ... -printf "%P\n"` | with two starting folders nobody sees which one a file is in | it answers only for one starting folder |
| `ls -R` inside the folder | nothing | it goes into the folder first |

<a id="sentences-for-the-instructions"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-sentences-for-the-instructions-dark.svg">
  <img src="assets/section-design-sentences-for-the-instructions-light.svg" alt="Sentences for the instructions" width="100%">
</picture>

The benchmark also keeps tests of reading, each in `sessions/NAME-result/result.json`: `short-outputs`, `short-outputs-again` and `new-forms`. Such a test says whether Claude answers questions as well from our short form as from the plain output. A unit names its test with `read`. It counts only for the program with the same hash, and it never switches a way on, because it says nothing about the price of a job. `table make` writes the reason `read-as-well` or `read-worse`.

`best.json` has a third list, `sentences`. The benchmark judges it by the same rule, from whole jobs. `table make` copies each one into a line of the table: `sentence`, then its name, on or off, the test, the number of examples, the reason and the text. A sentence belongs to no unit.

`setsuzoku sentences` prints those that are on. That is all the program does with them. We looked at three ways:

| Way | Why, or why not |
| --- | --- |
| **Print it, and the person puts it into the instructions** | chosen: it is the place that was measured, and a table cannot speak to an agent |
| Let the hook say it at the start of a session | another place than the measured one. And whoever changes a table could then give orders to the agent. A unit may do it with `text`, because its file has a fixed hash and the person installs it |
| Write it into `CLAUDE.md` during `setup` | the measured place, but the file belongs to the person, and taking a line out again can go wrong |

The second way becomes possible when a test has a side that does exactly this, and when tables are signed.

<a id="the-whole-job-test-that-is-missing"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-the-whole-job-test-that-is-missing-dark.svg">
  <img src="assets/section-design-the-whole-job-test-that-is-missing-light.svg" alt="The whole-job test that is missing" width="100%">
</picture>

A shorter `git diff` saves tokens in one output. If the agent then opens the file to see the lines around the change, the job costs more. No test of an output can show that. The plan stands in [the list of functions](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#whole-jobs-with-the-plain-ways-not-started) of the benchmark: four sides, 5 jobs in 13 projects, 2 wordings, 520 sessions. At $0.14 for a session, the average list price of our sessions so far, that is about $73, and half of it for the first part. The count that costs nothing is done, and it speaks against this test as it stands. In usual jobs, all ways without a loss [together can save 2.0% of the price at most](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#what-a-whole-job-can-save-at-most), and a recording of this size cannot see so little. So the jobs must be full of these commands, and the wrapper must act in them.

**It does not, so nobody records this test.** In [845 published sessions](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#how-often-a-wrapper-would-act) the wrapper would have acted in one. Claude Code joins commands in one line and writes the short forms of git by itself. The number that we had written down before the count was one of four sessions.

A test can have kinds of question, such as "who calls this function". The benchmark then says on or off for each kind. A command does not show which kind it belongs to. So this program calls a tool only if it is on for all kinds. A narrower rule, such as "only in a large project", needs a test that has the size of the project as a kind.

<a id="after-each-new-result"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-after-each-new-result-dark.svg">
  <img src="assets/section-design-after-each-new-result-light.svg" alt="After each new result" width="100%">
</picture>

```sh
setsuzoku update PATH/ai-tool-bench/results
```

This reads `best.json`, makes the table, prints what goes on and off and why, and installs it. `--look` stops after printing. Without news nothing is written. A session that runs keeps its choices, and the next one gets the new ones. `back` undoes it.

A file that is broken, has another form or holds one row twice changes nothing. A file with invented numbers is refused without `--invented`. `tests/choices.rs` walks through three releases with invented numbers: not proven, proven, proof lost. Three sessions that start in between each keep what they started with.

**The program does not fetch a table by itself**, because a table decides which programs run on your computer, and a hash that lies beside the table proves nothing about who made it. A fetch needs a table that the release signs in the step that makes its checksums, the public key inside this program, and a number that never goes down, so that nobody can hand out an old table as a new one.

A result about a tool without a description, such as codemod, has nothing to turn on. The table keeps it in a line `tested`, `update` tells when its verdict changes, and `setsuzoku tested` shows them all. So every new verdict arrives with new results, and without new code.

<a id="the-benchmark-of-the-wrapper-not-built"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-the-benchmark-of-the-wrapper-not-built-dark.svg">
  <img src="assets/section-design-the-benchmark-of-the-wrapper-not-built-light.svg" alt="The benchmark of the wrapper (not built)" width="100%">
</picture>

Written down now, before there is a result.

- **Sides:** no tool; the wrapper with an empty table (shows its own cost); the wrapper with the real table; each single tool alone.
- **Jobs:** only libraries that were used for no choice.
- **First question:** does the wrapper lower the cost of a job against no tool, with quality held? Quality counts as held if a loss of 10 points or more is excluded. If several functions are confirmed in one round, the limits are corrected for their number (Holm).
- **Second question, "best in every case":** for each single tool and each kind of job, a loss against that tool of more than the margin is excluded. All of these must hold. If one fails, we do not say it.
- **Third question:** the wrapper with an empty table is not slower and not dearer than no tool, beyond the margin.
- **Size:** with differences of about 25% between libraries (an assumption; the running benchmark will give the real number), a margin of 10% needs about 43 libraries, and 5% about 162. With six sides and one job each, that is 258 and 972 sessions. At $0.14 for a session, the average list price of our sessions so far, that is about $36 and $136, before repeats.

<a id="time-and-weight"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-time-and-weight-dark.svg">
  <img src="assets/section-design-time-and-weight-light.svg" alt="Time and weight" width="100%">
</picture>

**The table is provisional and must not be quoted.** The computer was busy (load 116 on 16 threads). `bench/weight.sh` measures the wrapper and every tool on the same inputs. It refuses to start while programs wait for a processor more than 10% of the time.

| 400 rounds, changing order | Added time, median | Memory |
| --- | ---: | ---: |
| wrapper, nothing matches | +1 ms | 2.6 MB |
| one shell script for each tool in between | +3 ms | 4.1 MB |
| wrapper with a filter that only copies | +4 ms | 2.8 MB |
| one Node script for each tool in between | +58 ms | 47 MB |

The aim is less than 10 ms for each call.

**The weight of each tool is not measured yet**, for the same reason. The words are fixed now: added time below 0.1 seconds is "not noticeable", up to 1 second "noticeable", above that "slow". Size on disk does not depend on the load: toon 0.1 MB (and it needs Node), jq 2.2 MB, html-to-markdown 4.6 MB, esbuild 11 MB, ponytail 13 MB, rtk 14 MB, caveman 32 MB, ast-grep 56 MB, difftastic 87 MB. The wrapper has about 1 MB.

<a id="rust-and-rattle"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-rust-and-rattle-dark.svg">
  <img src="assets/section-design-rust-and-rattle-light.svg" alt="Rust and Rattle" width="100%">
</picture>

The wrapper is written in Rust. The owner also wants the two small parts, the decision and the copying of bytes, in [Rattle](https://github.com/anthropics/rattle), a language whose programs come with proofs. Read at commit `3237c149`:

- **A whole wrapper in Rattle is not possible today.** Its guide says that a program "can't start a process" (`rattle/docs/GUIDE.md`, line 278, and `rattle/docs/REFERENCE.md`, line 521). The rules for system calls refuse `fork`, `execve` and `wait4` (`rattle/logic/linux/calls/src/Calls.antt`, about lines 551 to 554). Calling C code for it would enter as an unproven assumption.
- Its compiler has to be built from the source in several stages. The second of five is the first that can prove a user program. The later ones make the compiler faster and check that it can build itself. No stage checks the proofs about the compiler, so the compiler has to be trusted.
- `spec/README.md` describes the two parts, and `tests/shared.rs` tests any program against it. The Rust program passes. The Rattle program is not written: its compiler is not built yet, because the recordings of the benchmark come first.

<a id="licences"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-licences-dark.svg">
  <img src="assets/section-design-licences-light.svg" alt="Licences" width="100%">
</picture>

We copy no code of a tool. `unit add` fetches the original from its own address and checks the hash. So the licence of a tool counts between its authors and the person who installs it.

| Tool | Licence | A unit today |
| --- | --- | --- |
| rtk 1.4.0 | Apache-2.0 | yes |
| toon 4.4.0, esbuild 0.28.2, ast-grep 0.51.4, html-to-markdown 2.5.3, difftastic 0.72.0 | MIT | yes |
| jq 1.8.1 | MIT, with parts under other free licences | yes, as the simplest other way |
| caveman 5.1.0 | Apache-2.0; its name must not be used to suggest support | the text at the start only |
| ponytail 5.4.0 | MIT | the text at the start only |
| yek | MIT | no: it replaces a line with an inner command, which the wrapper leaves alone |
| Graphify | Apache-2.0 | no: it first builds a map of the project, which is not one command |
| comby, codemod | Apache-2.0 | no: they change files, so the original cannot run again after a failure |

For the same reason the functions of rtk for test output are not in the unit: a test run is not only reading. The parts of rtk that shorten `head` and `tail` need a rewritten number, which a description cannot say.

Our program uses only libraries with free licences (MIT, Apache-2.0, Zlib and the like). `build.sh` builds it with musl, which is MIT. A static build with glibc would put LGPL code into our file, so do not ship one. It also collects the licence texts of these libraries in `dist/LIBRARIES.txt`, and the archive that people download holds that file.

<a id="later"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-later-dark.svg">
  <img src="assets/section-design-later-light.svg" alt="Later" width="100%">
</picture>

Not built. Sizes are a guess: small is under 200 lines, medium under 800.

| What | Where it goes | Size |
| --- | --- | --- |
| Fetching tables, with a signature | a new step before `table use`, which stays the only way in. From The Update Framework: a version number never goes down, a table has an end date, the last good one stays when anything is wrong | medium, and somebody has to guard a key |
| Automatic updates | a timer that calls `update`; needs a way to say no | small |
| Going back over the network | a new table with a higher number and the old content | none, once tables are signed |
| The benchmark of the wrapper | in ai-tool-bench, as sides of its test with whole jobs | medium, plus the cost above |
| Other agents than Claude Code | a file beside `src/claude.rs` | small for each |

<a id="one-step-of-a-joined-line-tried-and-rejected"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-one-step-of-a-joined-line-tried-and-rejected-dark.svg">
  <img src="assets/section-design-one-step-of-a-joined-line-tried-and-rejected-light.svg" alt="One step of a joined line: tried and rejected" width="100%">
</picture>

Most lines of Claude Code hold several commands. After they ran, nobody can say which part of the output belongs to which command. Two ways to reach one step lost:

**Change the command before it runs.** The permission rules of the person would then judge another command than the one that Claude wrote. [We measured what that breaks](#claude-code).

**Put a folder in front of `PATH`.** A hook at the start of the session can write such a folder into `CLAUDE_ENV_FILE`. In it stand small programs named `git`, `grep` and so on. Each would shorten only what goes straight to Claude, and become the real program in every other case. The line stays as Claude wrote it. We tried this on 24 December 2026 with Claude Code 2.1.357, in a container without network, with a scripted model:

| Question | What we saw |
| --- | --- |
| Do the rules judge the same command? | yes: the normal mode asked the same questions, and a forbidden `wc` stayed forbidden |
| Can a pipe, `$(...)` or `>` be told from the output that Claude reads? | yes on Linux, with one exception: after `exec > file` the shell itself writes to the file, so the file would get the short text |
| Do `grep` and `find` reach the folder? | **no.** Claude Code gives its shell functions with these names, and they call search programs inside Claude Code. A function goes before `PATH`. Only `command grep`, `xargs` or a script gets there |
| Is it invisible? | no: `which git` prints the folder |
| How often could it act? | [too seldom](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#how-often-a-wrapper-would-act). No proven way comes to one of four sessions, the number that was written down before the count |

So the folder would add a start to every call of `git`, for all programs, and gain almost nothing. The time of a call was not measured, and macOS was not tried. It is worth another look if Claude Code stops bringing its own `grep`, or if a shorter `git diff` is proven.

**What is there instead: the finished output of the whole line.** A function of the way `line` changes no command and starts none again. After the line ended with exit code 0 and without a word on the standard error, it gets the line and the whole output. A function that was made for the command goes first. `joined` is the only such tool today. It has to find out itself which lines belong together, so it follows these rules:

- A line counts as a hit of `grep` only when the file that it names holds this text, at this line number when there is one. The tool reads the files for this and never prints anything from them.
- A path counts only when it is there. A list of `wc -l` counts only up to the line `total`, and only when that number is the sum of the ones above it. Commits, changes, long lists and `git blame` count only when the line asks for them.
- What `cat`, `sed`, `head`, `tail` or `grep` on one file printed is the text of that file. The tool reads the file and leaves each such line alone, also when it looks like a hit.
- With a loop, `$(...)`, a script or any program that it does not know, only hits with a line number count. Where such a program could print a file that the line does not name, nothing counts.
- A group ends with `==` where the next line could be read as one more line of it.
- The output is made again from the short text, once in the tool and once more by Setsuzoku. A part that does not come back stays as it was.

It costs saving to be this careful. On recorded lines of public sessions all printed text together got 6.3% shorter. Without the last sentence about unknown programs it was 6.9%.

<a id="decided"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-decided-dark.svg">
  <img src="assets/section-design-decided-light.svg" alt="Decided" width="100%">
</picture>

- The name of the program stands in `Cargo.toml`, and all code takes it from there. Tables and plans do not hold it. We publish nothing on npm or crates.io, so what stands there under our name is not ours. The npm package is built and tested with each release all the same. The release publishes it only when the variable `NPM_PUBLISH` of the repository is `yes`, and the name on npm has to be ours before that.
- **Every way to install gives the files of the GitHub release.** `packaging/pack.sh` puts the two archives into one npm package, one plugin and one Homebrew formula, and only the release workflow publishes them, from a tag. The npm package has no install script and no dependency, so a person who blocks scripts gets the same. One package holds both processors, 2 MB to download, because a package for each would need an owner and a publisher of its own.
- **The plugin comes as an archive with its SHA-256 in `.claude-plugin/marketplace.json`,** and Claude Code refuses another file. We did not take a hook that downloads the program at the first start, because a hook that fetches a program is a surprise. The hash has to be known before the tag, so the build gives the same bytes each time: `mise run pin` writes it, and the release stops when it differs. Do that last before a release, since every change of the program, a unit or the table changes it.
- **Two sets of hooks, one answer.** A hook of the plugin looks for the hooks of `setsuzoku setup` in the settings and is silent when they are there and their program is, too. It costs about 2 ms more for each command than the hook of the setup, because a small script first looks for the right program.
- **A Mac has to wait.** The program does not compile there, because it starts and watches your command with calls that only Linux has: `signalfd`, `pidfd_open`, `memfd_create`, `pipe2`, `close_range`, and `prctl` for the end of the parent. The promise that nothing differs rests on them, so each needs another way and the tests on a Mac. The units would also need programs for the Mac, each with a hash and a test of its own.
- The normal policy is `proven`: a way that needs the proof in whole jobs waits for it. `commands` is there for a person who asks.
- The wrapper changes the output after a command, and never the command.
- One rule, in the benchmark. "Off" counts at once, also in the middle of a session. Every other change waits for the next session.
- A user may switch on a function that is not proven. The list says "switched on by you".
- One test for each function in the benchmark. jq is a unit, because it is the simplest way that toon has to beat.
- Rust first. The parts in Rattle wait until the recordings of the benchmark are done.

<a id="open-for-the-owner"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-design-open-for-the-owner-dark.svg">
  <img src="assets/section-design-open-for-the-owner-light.svg" alt="Open for the owner" width="100%">
</picture>

**Whole jobs with Claude.** A function is on only when Claude did whole jobs with that version of the tool and nothing got worse. Without these sessions every function stays off, and they cost money.
