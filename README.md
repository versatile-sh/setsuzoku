# ai-tool-select

*Working name.* One wrapper around the tools that promise to save tokens for AI coding agents. For each command it asks a table: is a tool **proven** to help here? If yes, it calls that tool, unchanged. If not, your command runs as if nothing were installed. "Proven" means that whole jobs with an AI got cheaper and stayed as good, not only that one text got shorter.

## The first minute

Long data, code or web pages that you hand to an AI cost money each time it reads them. `paste` makes them shorter first. These lines come from a real run on 24 December 2026; `data.json` and `page.html` are a list of browser versions and a page of documentation.

**Install.** [Build the program](#try-it) and put `dist/ai-tool-select` into a folder of your `PATH`. Then, in this folder:

```console
$ ai-tool-select unit add units/jq.toml
jq 1.8.1 is installed, and its hash is right. Licence MIT, https://github.com/jqlang/jq
Functions: jq.json-compact, jq.pasted-json
$ ai-tool-select unit add units/html-to-markdown.toml
html-to-markdown 2.5.3 is installed, and its hash is right. Licence MIT, https://github.com/JohannesKaufmann/html-to-markdown
Functions: html-to-markdown.page, html-to-markdown.pasted-page
$ ai-tool-select table use tables/2026-12-24.tsv
```

The last line also prints what this table turns on, and why.

**JSON** gets shorter without another question, because our tests found nothing missing:

```console
$ ai-tool-select paste data.json > short.json
ai-tool-select: JSON, by jq.pasted-json: 37% shorter, 13863 to 8739 bytes. In our tests this way leaves nothing out.
```

**A web page** waits for your yes, because something is missing afterwards. Until then you get it back as it was:

```console
$ ai-tool-select paste page.html > page.md
ai-tool-select: unchanged: this is HTML, and html-to-markdown.pasted-page waits for your yes. Whole jobs cost 42.0% less with it, and in our tests 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing. If you want it: ai-tool-select accept 'html-to-markdown.pasted-page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
```

**To say yes,** copy the end of that line:

```console
$ ai-tool-select accept 'html-to-markdown.pasted-page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
html-to-markdown.pasted-page is on: you accepted that 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing.
It counts from the next `paste` on.
$ ai-tool-select paste page.html > page.md
ai-tool-select: HTML, by html-to-markdown.pasted-page: 69% shorter, 63245 to 19447 bytes. In our tests of this way 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing.
```

The percent in these lines is the length of your text. A whole job costs less by another number, which stands in the tables below. `ai-tool-select accept --not html-to-markdown.pasted-page` takes the yes back.

**From the clipboard:** copy, run `ai-tool-select paste --clipboard`, paste. This was tested only with stand-ins for the clipboard, and never with a real one.

**In every doubt the text comes back byte for byte:** no way is proven for it, the tool fails, or the result is not shorter.

## What is on today

| On today | Runs in its place | Gain |
| --- | --- | ---: |
| JSON that you paste | `jq -c .` | whole job cheaper by **6.7%** |
| `wc -l` | `rtk wc -l` | output shorter by **68.3%** |

These need your yes first, because they leave something out. `ai-tool-select waiting` shows the line for it.

| Text that you paste | Way | Whole job cheaper by | What it leaves out |
| --- | --- | ---: | --- |
| a web page | `html-text.pasted-page` | **45.7%** | 567 of 568 link addresses, 4 of 48 titles and 37 of 1,002 paragraph starts |
| a web page | `html-to-markdown.pasted-page` | **42.0%** | 12 of 568 link addresses and 8 of 1,002 paragraph starts |
| a JavaScript file | `esbuild.pasted-js` | **24.6%** | 500 of 533 comment starts, 31 of 115 function names, 44 of 1,543 text starts and 6 of 225 member names |

- The prices come from complete recordings of whole jobs with Claude: one question about one pasted text. A longer talk was not measured, and neither was a job in which Claude changes the text.
- JavaScript was measured with everything that esbuild shortens: no comments, and short names for local variables. TypeScript was not measured, so it stays as it is.

## Which commands have a winner today

`wc -l` is on, as the first command, once rtk is installed (`unit add units/rtk.toml`). For these a way is proven shorter and loses nothing:

| Command | Runs in its place | Shorter by | If that program is missing |
| --- | --- | ---: | --- |
| `find` | `find -printf %P` | **53.2%** | nothing changes |
| `grep -rn` | `git grep -n --heading` | **34.7%** | nothing changes |
| `git status` | `git status -sb` | **29.7%** | nothing changes |
| `git show` | `git show -U0 --format` | **22.4%** | nothing changes |
| `cat FILE.json` | `jq -c . FILE` | **19.3%** | nothing changes |
| `git log` | `git log --format` | **17.6%** | nothing changes |
| `ls -R` | `ls -R in the folder` | **9.0%** | nothing changes |

- **They wait, and are off.** Nobody has proven yet that a whole job with Claude gets cheaper or stays as good. All such ways together take at most 2.2% off a usual job.
- **You want them now?** One line turns them on, and `ai-tool-select back` takes it back:

```sh
ai-tool-select policy commands
```

**Who gains from this:** people, and agents that write the plain commands. Claude Code mostly does not. In [1,123 recorded sessions](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#how-often-a-wrapper-would-act) it wrote a short form of `git status` by itself, 234 of 234 times. It also joins commands in one line, and there the wrapper does not touch anything. It would have acted in one of these sessions.

## What stays untouched, and why

| What stays untouched | Why |
| --- | --- |
| `ast-grep.outline`, `esbuild.js-minify`, `esbuild.js-whitespace`, `rtk.find`, `rtk.git-diff`, `rtk.git-log`, `rtk.git-show`, `rtk.ls` | it loses information |
| `caveman.caveman`, `difftastic.git-diff`, `difftastic.git-diff-inline`, `ponytail.rules`, `rtk.diff`, `rtk.grep`, `rtk.read` | it saves nothing that is proven |
| `rtk.git-status`, `toon.json`, `toon.pasted-json` | a plain way does as well |
| `git-short.diff` | its win could be luck |
| `esbuild.pasted-js`, `html-text.page`, `html-text.pasted-page`, `html-to-markdown.page`, `html-to-markdown.pasted-page` | it leaves something out, and whole jobs were still cheaper and as good: it waits for your yes |
| `caveman.megacave`, `caveman.ultracave`, `rtk.git-branch` | no test has measured it |
| `wc-short.lines` | another way is on for the same command |

**Every other call stays as it is, too.** The wrapper becomes your command, with the same output, errors and exit code. The ways that leave something out [wait for your yes](#ways-that-wait-for-your-yes).

The names are those of `ai-tool-select list`. All tables are made by the program from the results of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), and a test compares them with this page.

| Tested, but this program cannot call it | For what | Result |
| --- | --- | --- |
| codemod 2.2.1 | make the same change in many places | its test with whole jobs is not complete yet |
| comby 1.9.0 | make the same change in many places | it saves nothing that is proven |
| graphify 0.9.133 | ask how a code base hangs together | its test with whole jobs is not complete yet |
| yq 4.55.1 | read a JSON file | it saves nothing that is proven |
| yek 0.26.0 | read a whole folder | it loses information |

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

`list` shows every function, on or off, with the reason from the benchmark. `tested` shows the results about tools that are not installed here.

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
ai-tool-select accept 'html-to-markdown.pasted-page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
ai-tool-select accept --not html-to-markdown.pasted-page
```

The line has to repeat the loss, word for word. When new results change the loss, your old yes ends and the wrapper asks again. Of two ways for the same thing only one can be on, and nothing chooses for you.

**The saving holds for the jobs that were recorded:** questions about one text that a person pasted. A name with `pasted` in it is a way for `paste`, and only there. When Claude itself reads the file with `cat`, nobody has measured the price yet.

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

The table is made again from `best.json`, the file in which the benchmark says what is best for what. A tool that won in whole jobs goes on. A tool that lost its proof goes off. Nobody writes a table by hand. A new result about a tool that is not installed here is told, too.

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

The tables at the top of this page come from there, too: `ai-tool-select table page tables/2026-12-24.tsv`.

## Check it yourself

| Command | What it shows |
| --- | --- |
| `cargo test` | pass through, failures, signals, tables, sessions, setup and removal |
| `bench/claude.sh CLAUDE FAKEMODEL` | the real Claude Code in a container without network, with a scripted model |
| `bench/weight.sh STORE INPUTS` | time and memory of the wrapper and of each tool; refuses while the computer is busy |
| `bench/together.sh STORE INPUTS` | what happens when two tools meet |

It runs on Linux with an x86-64 processor. Other systems are not tried, and neither are their clipboards.

Why it is built this way, what is not proven, and what comes later: [docs/DESIGN.md](docs/DESIGN.md). The two parts that carry the promise are described in [spec/README.md](spec/README.md).

MIT licence.
