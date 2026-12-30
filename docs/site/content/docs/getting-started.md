---
title: "Install and first run"
seoTitle: "Install Setsuzoku for Claude Code on Linux · Setsuzoku"
description: "Install Setsuzoku with one line in the shell, as a Claude Code plugin or with Homebrew. One command then shows the whole list and asks you."
updated: "2026-12-29"
---

Setsuzoku is a tool switch for coding agents. It calls a tool that saves tokens only where tests have shown that it saves and loses nothing. It runs on Linux, on x86-64 and arm64. Take one line.

## In the shell

```sh
curl -fsSL https://setsuzoku.versatile.sh | sh
```

To a command line this address answers with [`install.sh`](https://github.com/versatile-sh/setsuzoku/blob/main/install.sh), and to a browser with this site. The script downloads the newest release, checks its SHA-256 and writes two places, `~/.local/bin/setsuzoku` and `~/.setsuzoku/start/`. It never needs sudo and changes no other file.

To take it away: `setsuzoku removal --yes`, then delete the program and the folder `~/.setsuzoku`.

## Claude Code

```sh
claude plugin marketplace add versatile-sh/setsuzoku && claude plugin install setsuzoku@setsuzoku
```

To take it away: `claude plugin uninstall setsuzoku@setsuzoku`.

## Homebrew

```sh
brew install versatile-sh/tap/setsuzoku
```

To take it away: `setsuzoku removal --yes; brew uninstall setsuzoku`.

## One command sets it up

```sh
setsuzoku start
```

It shows the whole list first, with the size and the address of each tool, and downloads after your yes. `setsuzoku back` takes all of it back. `start` works from version 0.3.1 on.

After `setsuzoku start`, 17 ways are on after a yes to the two web page ways, and 15 without it. In [our test](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/overall-usual-start.md) of what 0.3.0 has, that made whole jobs cost 11% less in a first session and 22% less in a session soon after another one (a typical job 9.5% and 18.9% cheaper), and 143 of 144 jobs were right, with and without Setsuzoku: 144 jobs in 24 Go projects, Claude Code 2.1.357, claude-sonnet-5-6, medium effort, on 29 December 2026. All jobs were short, and the smaller start of `setsuzoku claude` was off. 0.3.1 sets these ways up with one command and saves no more than that.

## What it turns on, and what it asks

- **Four are proven, each by itself:** pasted JSON two ways, and the map of your code for two kinds of question. The map needs Docker.
- **Eleven are on because the whole set was measured together:** short forms for `find`, `ls`, `grep`, `git log`, `git diff` and others. Claude reads them as well as the plain output, and no saving is proven for any of them alone.
- **Two for pasted web pages ask you first,** because a small part is left out.
- **Then it offers what else saves and leaves something out:** pasted JavaScript, pasted logs, and a Claude Code with four built-in tools. Each is a question of its own, and the normal answer is no. The 11% does not include these.
- **A tool that cannot run here is named with the reason,** and the others go on. On arm64 that is most of them.
- **What you switched off or took away stays so.** A second run changes nothing that is right already.
- **Without a terminal nothing is asked.** What leaves something out stays off, and the command for each is printed. `setsuzoku start --yes` does the same in a terminal.
- **It never changes the settings of Claude Code.** The plugin brings its hooks. With another install, `setsuzoku setup` shows that change, and `setsuzoku setup --yes` makes it.

## What each way does

All of them give the same program, byte for byte the one of the [GitHub release](https://github.com/versatile-sh/setsuzoku/releases). None builds anything. The plugin and Homebrew run no script while they install; the line for the shell is a script, and `curl -fsSL https://setsuzoku.versatile.sh | less` shows it to you first.

- **The plugin brings the hooks,** so `setsuzoku start` is the only command that you need. If you ran it too, only one of the two answers. Inside Claude Code the lines are `/plugin marketplace add versatile-sh/setsuzoku` and `/plugin install setsuzoku@setsuzoku`. Claude Code checks the SHA-256 of the plugin before it unpacks it. The shell of Claude then knows the command `setsuzoku`, and your own terminal does not: for `setsuzoku paste` or the screen, install it with Homebrew too.
- **The script brings the program, the table and the descriptions of the tools.** `setsuzoku setup` adds the hooks when you want them.
- **Homebrew brings the program only.** `setsuzoku setup` adds the hooks when you want them. Take them out with `setsuzoku removal --yes` **before** you uninstall, because Homebrew cannot do that for you.
- **Another system gets a clear no.** On a Mac, Homebrew refuses to install, and the plugin says once that it does nothing there. [What a Mac would need](/docs/limits#a-mac-has-to-wait).
- **On arm64 fewer ways work.** Most tools that we tested, and our own programs in `flavors/`, are x86-64 programs. `setsuzoku unit add` refuses them there. The ways that only call your own programs work, such as `git-short`, and `setsuzoku claude`.
- **Your choices and the ledger stay** in `~/.setsuzoku` after each way of removing. Delete that folder to forget them too.

## The archive by hand

**The archive by hand.** This downloads the newest release, checks its SHA-256, unpacks it into a folder of its own and runs it once:

```sh
from=https://github.com/versatile-sh/setsuzoku/releases/latest/download
archive=setsuzoku-linux-$(uname -m).tar.gz
curl -fsSL -O $from/$archive -O $from/checksums.txt &&
  sha256sum --check --ignore-missing checksums.txt &&
  mkdir -p setsuzoku && tar -xzf $archive -C setsuzoku &&
  ./setsuzoku/setsuzoku --version
```

Then copy `setsuzoku/setsuzoku` into a folder of your `PATH`. The folder also holds the descriptions of the tools (`units/`), the table (`table.tsv`) and the set for `setsuzoku start` (`start.tsv`). [`install.sh`](https://github.com/versatile-sh/setsuzoku/blob/main/install.sh) does the same and puts the files into their places. With [GitHub's command line](https://cli.github.com), `gh attestation verify $archive --repo versatile-sh/setsuzoku` shows that this repository built the file.

To build it yourself you need Docker, and `./build.sh` makes the file `dist/setsuzoku`.

**We publish nothing on npm:** a package with this name there is not ours.

## One real run

On 24 December 2026: a tool, the table, then a pasted JSON file gets shorter.

```console
$ setsuzoku unit add units/jq.toml
jq 1.8.1 is installed, and its hash is right. Licence MIT, https://github.com/jqlang/jq
Functions: jq.json-compact, jq.pasted-json
$ setsuzoku table use tables/today.tsv
$ setsuzoku paste data.json > short.json
setsuzoku: JSON, by jq.pasted-json: 37% shorter, 13863 to 8739 bytes. Our tests: nothing of the text is lost.
```

## Works well with

- [The bench](https://bench.versatile.sh) holds the tests that the table rests on, also the ones that went badly. Read them before you accept a way that leaves something out.
- [Mitoshi](https://mitoshi.versatile.sh) gives Claude Code a GitHub Actions run through a read-only MCP server: the failures first, then what makes the run slow, in one prompt with a limit on its length.
- [vxc](https://vxc.versatile.sh) checks the Go code that an agent writes. Its linter answers in JSON with the file, the line and the rule of each finding, and a hook of Claude Code can run it after each edit.
