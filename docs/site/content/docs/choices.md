---
title: "Your choices"
seoTitle: "Turn a tool on or off, or accept a loss · Setsuzoku"
description: "Switch one way on or off, accept a way that leaves something out, choose a policy for all of them, undo the last change or stop everything."
updated: "2026-12-29"
---

| Command | What it does |
| --- | --- |
| `setsuzoku accept 'FUNCTION: LOSS'` | turns on a way that leaves something out. You repeat what it loses, word for word. When new results change the loss, your old yes ends and the program asks again |
| `setsuzoku policy commands` | turns on every way that is proven shorter on its command and loses nothing. Of two ways for one command, the shorter one runs if its program is there |
| `setsuzoku policy proven` | the normal state: only a way that was also tested in whole jobs, without harm, is on |
| `setsuzoku switch FUNCTION on\|off\|auto` | overrules the table for one function |
| `setsuzoku back` | undoes the last change |
| `setsuzoku off` | stops everything at once |

**A saving holds for the jobs that were recorded:** questions about one text that a person pasted. A name with `pasted` in it is a way for `paste`, and only there. When Claude itself reads the file with `cat`, nobody has measured the price yet.

## Sentences at the end of a request

**Sentences at the end of a request.** After your yes, a request that ends with `+NAME` also tells Claude one sentence. All are off until then. `+holes` asks it to repair the security holes that are already there, `+defects` to name only real defects with an input and a wrong result, and `+decided` to note what you decided for the next session. **`+holes` is tested in whole jobs:** Claude repaired a small service 60 times with it and 60 times without it. 59 services had nothing left to repair with it and 3 without it, a job cost 72% more and took more than twice the time. Without it, Claude often named the holes and asked whether to repair them. The page of that test is still being written. **Nobody has tested `+defects` and `+decided` in whole jobs**, so their price and their use are not known. `+attacker` costs 73.5% more for a typical job. To switch one on: `setsuzoku accept 'holes: a job costs 72% more'`, and `setsuzoku accept --not holes` takes it back.

## The price of a skill

**The price of a skill, when it starts.** `setsuzoku accept 'skill-prices: it tells you what four skills cost in our test, and Claude reads nothing of it'` turns it on. It is off until then. When `blast-radius`, `unslop`, `code-review-and-quality` or `security-and-hardening` starts, you read what our test found. The skill starts as before, and Claude is told nothing.

## New results

**When there are new results:** `setsuzoku update PATH/ai-tool-bench/results --look` shows what would change, and why. Without `--look` it changes it, from the next session on. A tool that is proven goes on. A tool that lost its proof goes off.
