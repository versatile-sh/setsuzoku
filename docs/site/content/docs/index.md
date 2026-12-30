---
title: "What is Setsuzoku"
seoTitle: "What is Setsuzoku, a tool switch for agents · Setsuzoku"
description: "Setsuzoku stands between a coding agent and tools that promise to save tokens. It calls one only where a benchmark has proven that it helps."
updated: "2026-12-29"
---

Setsuzoku is a tool switch for coding agents. It calls a tool that saves tokens only where tests have shown that it saves and loses nothing. Many tools promise to save tokens; some do it only for one command, and some lose what the agent needed. Everything that is not **proven** runs as if nothing were installed. The tests are public, on [the bench](https://bench.versatile.sh).

## How it works

1. **`setsuzoku start` adds the tools,** or you add single ones. They come unchanged from their makers, checked by hash.
2. **The table says on or off.** It cannot bring in a program.
3. **A tool wins:** the two join, and the tool runs for your command.
4. **No tool wins,** or the tool fails, is too slow or saves no text: your command runs as it always did.
5. **New results make a new table.** `setsuzoku update` tells you what changes, and why.

## What you can rely on

- **Nothing chosen, nothing changed.** The program becomes your command: same output, same errors, same order, same exit code, same signals.
- **A tool that fails was never there.** If it crashes, takes too long, gives a wrong exit code or a text that is not shorter, the original output stays.
- **A table cannot bring in a program.** It can only say on or off for tools that you installed, in the version that was measured.
- **Tools stay the originals.** We copy no code and change nothing in them. Each has its own licence; the list is in the [design](/docs/units#licences).
- **It is no sandbox.** Tools run with your rights, and we do not check their code. [SECURITY.md](https://github.com/versatile-sh/setsuzoku/blob/main/SECURITY.md) says more, and where to report a hole.

Linux is the only system that it runs on. We work on x86-64; on arm64 the same tests run before each release.

## Next

- [Install and first run](/docs/getting-started)
- [What is on today](/docs/today)
- [Limits](/docs/limits)
