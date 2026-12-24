# ai-tool-select

*Working name.* One wrapper around the tools that promise to save tokens for AI coding agents. For each command it asks a table: is a tool **proven** to help here? If yes, it calls that tool, unchanged. If not, your command runs as if nothing were installed.

**Today the table switches nothing on.** Of 23 functions of nine tools, none is proven to help in the published results of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench). So the wrapper changes nothing, and that is the right answer. There is no reason to install it yet.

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

`list` answers like this:

```
0 of 1 functions are on. Every command passes through unchanged.

off jq.json-compact  a JSON file without the spacing
    only a candidate: tokens -19.3% against raw with quality held, 16 independent examples, but no model was asked whether a job still succeeds
```

You have the last word. `switch FUNCTION on|off|auto` overrules the table, `back` undoes the last change, and `off` stops everything at once.

### Claude Code

```sh
ai-tool-select setup          # shows the change of your settings, writes nothing
ai-tool-select setup --yes    # makes it
ai-tool-select removal --yes  # takes it back, byte for byte
```

It works only on simple Bash commands, and only if Claude Code asks no questions about Bash. A changed command would bring up a question that the original does not. A running session keeps its choices; a change counts from the next one.

## What you can rely on

- **Nothing chosen, nothing changed.** The wrapper becomes your command: same output, same errors, same order, same exit code, same signals.
- **A tool that fails was never there.** If it crashes, takes too long or gives a wrong exit code, your command runs.
- **A table cannot bring in a program.** It can only say on or off for tools that you installed, in the version that was measured.
- **Tools stay the originals.** We copy no code and change nothing in them. Each has its own licence; the list is in the [design](docs/DESIGN.md#licences).

## Add a tool

Write one file in `units/`. It says where the tool comes from, its SHA-256, its licence, and for each function the command, the flags and the call. [`units/jq.toml`](units/jq.toml) is a short example. Then make the table again:

```sh
ai-tool-select table make --results PATH/ai-tool-bench/results --units units --version 2026-12-24 > tables/2026-12-24.tsv
```

Nobody writes a table by hand.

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
