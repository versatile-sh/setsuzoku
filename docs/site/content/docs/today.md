---
title: "What is on today"
seoTitle: "Which token savers are on today · Setsuzoku"
description: "The ways that are on today, the ones that ask you first, the ones that wait for a last proof and the ones left alone, each with its reason."
updated: "2026-12-29"
---

As of 29 December 2026: **4** on, **7** ask you first, **17** wait for a last proof, **44** left alone. The program makes these groups from the results of [the bench](https://bench.versatile.sh), which holds the proof of each. `setsuzoku list` says the same on your computer.

## On

- JSON that you paste, by `flavors json`
- JSON that you paste, by `jq -c .`
- A map of your code, for two questions: what breaks when a function changes, and how one function reaches another

**`flavors json` has one weakness.** All but one of the answers named the right value, 298 of 299. In 6 of 299 Claude also said something false beside the right value, against 1 of 299 with plain JSON. When `paste` says that nothing of the text is lost, it speaks of the text, not of what Claude answers.

**JSON with a wide table goes to `jq -c .`.** Where `flavors json` would write a table of ten or more columns, jq takes the text, as long as it is on. Old recordings gave a hint, and no proof, that such tables make Claude reason more. A test on new files is under way, and nobody has measured the price of the two ways together. Without jq, `flavors json` takes this text too, and `paste --by flavors` always takes it. Wide JSON that has no spaces already stays as it is, because jq cannot make it shorter.

**A map of your code is on for two questions:** what breaks when a function changes, and how one function reaches another. With [Graphify](/docs/graphify) added, whole jobs cost 14% less in our test, all of them added up. For "who calls this?" it stays off. It costs a little by itself: in a session where the map can be used, Claude reads our two sentences about it once, at the start, about 61 tokens.

## Asks you first

These leave something out, and whole jobs were still cheaper and as good. `setsuzoku waiting` shows the line that turns one on.

- a web page as plain text, on a page and on a pasted page (`html-text.page`, `html-text.pasted-page`)
- `html-to-markdown.pasted-page`
- `page.pasted-page`, a pasted web page without its markup
- `esbuild.pasted-js`, a pasted JavaScript file
- `log.pasted-log`, a pasted log with each time once
- `claude-short.four-tools`, Claude Code with only Bash, Edit, Read and Write

## Waits for a last proof

Proven shorter on its command, or read by Claude as well as the plain output. Nobody has proven that a whole job gets cheaper.

- **They wait, and are off.** Nobody has proven yet that a whole job with Claude gets cheaper or stays as good. All such ways together take at most 1.4% off a usual job.
- **You want them now?** `setsuzoku policy commands` turns them on, and `setsuzoku back` takes it back.

**Five more ways, which Claude reads as well:** `lists.find`, `lists.ls`, `changes.diff`, `changes.show` and `blame.lines`. The first four passed [a test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-again-result/README.md) with 34 public projects, and `git blame` passed [an earlier one](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md). Claude answered questions about one output. Neither test says anything about the price or the time of a whole job, so all five stay off until you say, for example, `setsuzoku switch lists.find on`.

**Six new ways for the output of commands:** `search` for `grep`, `git grep` and `rg`, `history.log`, `paths.ls-files`, `status.status`, `counts.wc`, and `joined.lines` for a line of several commands. Each output can be made again from its short form byte for byte, and Setsuzoku does that in every call before Claude gets the text. On 26 public projects and one of ours a typical output had 9% to 42% fewer tokens, counted with o200k, which is not the count of Claude ([the exam](https://github.com/versatile-sh/setsuzoku/blob/main/flavors/EXAM.md#search-history-paths-and-lines-of-several-commands-2026-12-28)). In [a test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/new-forms-result/README.md) Claude answered as well from `search`, `history.log`, `paths.ls-files` and `joined.lines`; `status.status` and `counts.wc` are not tested. No saving in whole jobs is proven, so all six are off.

**Who gains from this:** people, and agents that write the plain commands. Claude Code mostly does not. In [1,266 recorded sessions](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#how-often-a-wrapper-would-act) it wrote a short form of `git status` by itself, 349 of 349 times. It also joins commands in one line, and there the wrapper does not touch anything unless you turn on `joined.lines`, which is newer than this count. It would have acted in one of these sessions.

## Left alone

Everything else stays untouched: it loses something, no saving is proven, its win could be luck, a simpler way is as good, or nobody tested it. [Every way, with its reason](https://github.com/versatile-sh/setsuzoku/blob/main/docs/TABLES.md).
