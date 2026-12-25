# Changelog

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
