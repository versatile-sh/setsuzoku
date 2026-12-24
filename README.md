# ai-tool-select

*Working name.* One wrapper around the tools that promise to save tokens for AI coding agents. For each command it asks a table: is a tool **proven** to help here? If yes, it calls that tool, unchanged. If not, your command runs as if nothing were installed.

## What it takes over today

**None of 29 by itself.** The wrapper knows 23 calls of nine tools, and 6 shorter ways without any tool. The table is made from the results of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), and none of the calls has passed every question there. So every command passes through untouched. Two ways to read a web page [wait for your yes](#ways-that-wait-for-your-yes).

| Calls | Where they stand |
| --- | --- |
| **2 are close:** `jq -c` for a JSON file, `rtk wc -l` | shorter, and no fact is lost. No whole job with Claude has used them yet |
| **4 ways without a tool are close, too:** `git status -sb`, `git show -U0`, `git log --format`, `wc -l < file` | the same. They need no download |
| 1 way without a tool could be luck | `git diff -U0` |
| **2 made whole jobs cheaper and leave something out** | a web page through html-to-markdown, or without its tags |
| 8 lose information | rtk for `find`, `ls`, `git log`, `git diff` and `git show`, the outline of ast-grep, both forms of esbuild |
| 2 only do what a plain way does as well | rtk for `git status` prints the same as `git status -sb`; toon is not proven to beat `jq -c` |
| 5 save nothing that is proven | rtk for `grep`, `cat` and `diff`, both forms of difftastic |
| 5 have no test yet | rtk for `git branch -a`, the three texts of caveman, ponytail |

You can switch one on yourself, for example `ai-tool-select switch jq.json-compact on`. The list then says that it was you.

**One sentence is measured, too, and it is off.** The benchmark also asks whether a sentence in your own instructions makes whole jobs cheaper. Only a first part of that test is recorded, and it does not show yet that the work stays as good.

**What happens to every other call:** nothing. The wrapper becomes your command, with the same output, errors and exit code.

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

You have the last word. `switch FUNCTION on|off|auto` overrules the table, `back` undoes the last change, and `off` stops everything at once.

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

The table is made again from `best.json`, the file in which the benchmark says what is best for what. A tool that won goes on. A tool that lost its proof goes off. Nobody writes a table by hand.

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
