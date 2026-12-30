---
title: "Limits"
seoTitle: "Does Setsuzoku run on a Mac? Its limits · Setsuzoku"
description: "Setsuzoku runs only on Linux, on x86-64 and, with fewer ways, on arm64. This page says what a Mac would need and what is not proven yet."
updated: "2026-12-29"
---

## Linux only

Linux is the only system that it runs on. We work on x86-64; on arm64 the same tests run before each release.

**On arm64 fewer ways work.** Most tools that we tested, and our own programs in `flavors/`, are x86-64 programs. `setsuzoku unit add` refuses them there. The ways that only call your own programs work, such as `git-short`, and `setsuzoku claude`.

## A Mac has to wait

The program does not compile there, because it starts and watches your command with calls that only Linux has: `signalfd`, `pidfd_open`, `memfd_create`, `pipe2`, `close_range`, and `prctl` for the end of the parent. The promise that nothing differs rests on them, so each needs another way and the tests on a Mac. The units would also need programs for the Mac, each with a hash and a test of its own.

## Nothing on npm

We publish nothing on npm or crates.io: a package with this name there is not ours.

## It is no sandbox

Tools run with your rights, and we do not check their code. [SECURITY.md](https://github.com/versatile-sh/setsuzoku/blob/main/SECURITY.md) says more, and where to report a hole.

## What the numbers hold for

- The prices come from complete recordings of whole jobs with Claude: one question about one pasted text. A longer talk was not measured, and neither was a job in which Claude changes the text.
- JavaScript was measured with everything that esbuild shortens: no comments, and short names for local variables. TypeScript was not measured, so it stays as it is.

**A saving holds for the jobs that were recorded:** questions about one text that a person pasted. A name with `pasted` in it is a way for `paste`, and only there. When Claude itself reads the file with `cat`, nobody has measured the price yet.

**From the clipboard:** copy, run `setsuzoku paste --clipboard`, paste. This was tested only with stand-ins for the clipboard, and never with a real one.

## Is one wrapper best in every case

The idea: if we know the best tool for each thing, a wrapper that picks it must win everywhere. Four things stand against it.

The best of many tools looks good by luck, so a test has to be stricter the more functions there are. Tools disturb each other, so the wrapper uses at most one for one situation. A change of the beginning of the talk costs full price again. And the wrapper costs time, which is not measured on a quiet computer yet.

And there is a limit that no test removes: "every case" has no end. The most we could ever say is "not worse than each single tool in each kind of job that we measured, within a margin".
