---
title: "The screen, and what it did for you"
seoTitle: "See and switch every token saver in one screen · Setsuzoku"
description: "Type setsuzoku to open a screen with every way, on or off, each with its proof. You switch it there and read what got shorter for you."
updated: "2026-12-29"
---

`setsuzoku` opens a screen with every way, on or off: switch it there, sorted by state or by what you do, with its proof.

## See what it does

| Command | What it shows |
| --- | --- |
| `setsuzoku` | a screen with every way, on or off: switch it there, sorted by state or by what you do, with its proof |
| `setsuzoku list` | every function, on or off, with the reason from the benchmark |
| `setsuzoku explain -- cat data.json` | what would happen with this command |
| `setsuzoku waiting` | the ways that wait for your yes: the saving, the loss, the proof |
| `setsuzoku tested` | the results about tools that are not installed here |
| `setsuzoku sentences` | sentences for your own instructions that are proven to help; today there is none. You put them there yourself, never the program |

## What it did for you

**What it did for you:** `setsuzoku gain` says it in a few lines, and `setsuzoku gain --json` says it to a program:

```console
$ setsuzoku gain
Today     1 of 2 calls got shorter: 12,000 to 8,000 bytes, 33% less, about 1,000 tokens less
All time  3 of 7 calls got shorter: 36,000 to 19,000 bytes, 47% less, about 4,250 tokens less
Best      jq.pasted-json, 16,000 bytes less in all
No help   lists.find, the original was given in 4 of 5 calls
Left out  1 of 8 calls, because the size of the original is not known
Tokens are an estimate, 4 bytes to a token. More: setsuzoku page
```

These numbers are invented, from a test. No line speaks of money, because only tests of whole jobs measure that. `setsuzoku page` opens one page with every way. Both read a small ledger in `~/.setsuzoku`, which holds only times, sizes and names of ways, never a text, a path or a command line, and is never sent anywhere. `setsuzoku ledger off` stops it and `setsuzoku ledger clear` empties it.

**What the ledger takes on disk:** about 46 bytes for each call that a way handled, so 1,000 calls are 46 KB. At 1 MiB, after about 22,800 calls, older calls are added up by day, and the file is small again: 27 KB in our measurement. The page beside it takes about 9 KB.

## In the status line of Claude Code

**In the status line of Claude Code,** if you want it. It is off, and Setsuzoku never writes this setting, because Claude Code has room for only one status line and it may be yours. Without one, add this to `~/.claude/settings.json`:

```json
"statusLine": { "type": "command", "command": "setsuzoku gain --line" }
```

With a script of your own, add the line `setsuzoku gain --line` at its end. It prints, for example, `setsuzoku: 33% less to read in 2 calls today`, and nothing on a day without a call. It needs `setsuzoku` in your own `PATH`.
