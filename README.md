# ai-tool-select

*Working name.* One wrapper around the tools that promise to save tokens for AI coding agents. For each command it asks a table: is a tool **proven** to help here? If yes, it calls that tool, unchanged. If not, your command runs as if nothing were installed. "Proven" means that whole jobs with an AI got cheaper and stayed as good, not only that one text got shorter.

## Which commands have a winner today

| Command | Runs in its place | Shorter by | If that program is missing |
| --- | --- | ---: | --- |
| `wc -l` | `rtk wc -l` | **68.3%** | `wc -l < file`, 65.9% |
| `find` | `find -printf %P` | **53.2%** | nothing changes |
| `grep -rn` | `git grep -n --heading` | **34.7%** | nothing changes |
| `git status` | `git status -sb` | **29.7%** | nothing changes |
| `git show` | `git show -U0 --format` | **22.4%** | nothing changes |
| `cat FILE.json` | `jq -c . FILE` | **19.3%** | nothing changes |
| `git log` | `git log --format` | **17.6%** | nothing changes |
| `ls -R` | `ls -R in the folder` | **9.0%** | nothing changes |

- **All of them wait, and all are off.** Each is proven shorter on its command and loses nothing. Nobody has proven yet that a whole job with Claude gets cheaper or stays as good. All such ways together take at most 2.0% off a usual job.
- **You want them now?** One line turns them on, and `ai-tool-select back` takes it back:

```sh
ai-tool-select policy commands
```

**Who gains from this:** people, and agents that write the plain commands. Claude Code mostly does not. In [845 recorded sessions](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#how-often-a-wrapper-would-act) it wrote a short form of `git status` by itself, 198 of 198 times. It also joins commands in one line, and there the wrapper does not touch anything. It would have acted in one of the 845 sessions.

## What stays untouched, and why

| What stays untouched | Why |
| --- | --- |
| `ast-grep.outline`, `esbuild.js-minify`, `esbuild.js-whitespace`, `rtk.find`, `rtk.git-diff`, `rtk.git-log`, `rtk.git-show`, `rtk.ls` | it loses information |
| `difftastic.git-diff`, `difftastic.git-diff-inline`, `rtk.diff`, `rtk.grep`, `rtk.read` | it saves nothing that is proven |
| `rtk.git-status`, `toon.json` | a plain way does as well |
| `git-short.diff` | its win could be luck |
| `html-text.page`, `html-to-markdown.page` | it leaves something out, and whole jobs were still cheaper and as good: it waits for your yes |
| `caveman.caveman`, `caveman.megacave`, `caveman.ultracave`, `ponytail.rules`, `rtk.git-branch` | no test has measured it |

**Every other call stays as it is, too.** The wrapper becomes your command, with the same output, errors and exit code. Two ways to read a web page [wait for your yes](#ways-that-wait-for-your-yes).

The names are those of `ai-tool-select list`. Both tables are made by the program from the results of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), and a test compares them with this page.

## Try it

You need Docker. This builds one file, `dist/ai-tool-select`, and installs nothing.

```sh
./build.sh
./demo/run.sh
```

The demonstration uses two **invented** tables and two invented tools in an empty folder. The second table turns one function off and another on, without a new build. Then it goes back.

## Use

```sh
ai-tool-select unit add units/jq.toml            # fetch a tool, check its hash
ai-tool-select table use tables/2026-12-24.tsv   # use the measured table
ai-tool-select list                              # every function: on or off, and why
ai-tool-select explain -- cat data.json          # what would happen with this command
```

`list` shows every function, on or off, with the reason from the benchmark.

You have the last word:

| Command | What it does |
| --- | --- |
| `ai-tool-select policy commands` | turns on every way that is proven shorter on its command and loses nothing. Of two ways for one command, the shorter one runs if its program is there |
| `ai-tool-select policy proven` | the normal state: only a way that won in whole jobs is on |
| `ai-tool-select switch FUNCTION on\|off\|auto` | overrules the table for one function |
| `ai-tool-select back` | undoes the last change |
| `ai-tool-select off` | stops everything at once |

### Ways that wait for your yes

Some ways leave something out, and whole jobs with them were still cheaper and as good. The wrapper never uses such a way by itself. You read what is missing, and decide.

```sh
ai-tool-select waiting        # the saving, the loss, the proof, and the line for your yes
ai-tool-select accept 'html-to-markdown.page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
ai-tool-select accept --not html-to-markdown.page
```

The line has to repeat the loss, word for word. When new results change the loss, your old yes ends and the wrapper asks again. Of two ways for the same thing only one can be on, and nothing chooses for you.

**The saving holds for the jobs that were recorded:** questions about facts of one page of documentation, where a person pasted the page. When Claude itself reads the page with `cat`, nobody has measured the price yet.

### A sentence for your instructions

```sh
ai-tool-select sentences      # the proven ones, and nothing else; today it prints nothing
```

The text comes from the benchmark, word for word as it was measured. In the test it stood in the personal instructions, `~/.claude/CLAUDE.md`. You put it there yourself. The wrapper never hands it to an agent, because then a table could tell your agent what to do. When a sentence loses its proof, `update` tells you to take it out again.

### When there are new results

```sh
ai-tool-select update PATH/ai-tool-bench/results --look   # what would change, and why
ai-tool-select update PATH/ai-tool-bench/results          # use it from the next session on
```

The table is made again from `best.json`, the file in which the benchmark says what is best for what. A tool that won in whole jobs goes on. A tool that lost its proof goes off. Nobody writes a table by hand.

### Claude Code

```sh
ai-tool-select setup          # shows the change of your settings, writes nothing
ai-tool-select setup --yes    # makes it
ai-tool-select removal --yes  # takes it back, byte for byte
```

Your command always runs first, unchanged, under your own rules. If a tool is proven for it, Claude then reads the shorter text of the tool. So no new question about permission comes up. Commands with a pipe, a variable or a star are left alone. A running session keeps its choices; a change counts from the next one.

## What you can rely on

- **Nothing chosen, nothing changed.** The wrapper becomes your command: same output, same errors, same order, same exit code, same signals.
- **A tool that fails was never there.** If it crashes, takes too long, gives a wrong exit code or a text that is not shorter, the original output stays.
- **A table cannot bring in a program.** It can only say on or off for tools that you installed, in the version that was measured.
- **Tools stay the originals.** We copy no code and change nothing in them. Each has its own licence; the list is in the [design](docs/DESIGN.md#licences).

## Add a tool

Write one file in `units/`. It says where the tool comes from, its SHA-256, its licence, and for each function the command, the flags and the call. [`units/jq.toml`](units/jq.toml) is a short example. The line `measured` names the test in the benchmark. The table in this repository is made like this:

```sh
ai-tool-select table make PATH/ai-tool-bench/results --units units > tables/2026-12-24.tsv
```

The two tables at the top of this page come from there, too: `ai-tool-select table page tables/2026-12-24.tsv`.

## Check it yourself

| Command | What it shows |
| --- | --- |
| `cargo test` | pass through, failures, signals, tables, sessions, setup and removal |
| `bench/claude.sh CLAUDE FAKEMODEL` | the real Claude Code in a container without network, with a scripted model |
| `bench/weight.sh STORE INPUTS` | time and memory of the wrapper and of each tool; refuses while the computer is busy |
| `bench/together.sh STORE INPUTS` | what happens when two tools meet |

It runs on Linux with an x86-64 processor. Other systems are not tried.

Why it is built this way, what is not proven, and what comes later: [docs/DESIGN.md](docs/DESIGN.md). The two parts that carry the promise are described in [spec/README.md](spec/README.md).

MIT licence.
