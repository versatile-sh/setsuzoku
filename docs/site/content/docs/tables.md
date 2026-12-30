---
title: "The tables"
seoTitle: "How the on and off table is made · Setsuzoku"
description: "The table says only whether a tool is on or off for a command. A program makes it from the results of the benchmark, never a person."
updated: "2026-12-29"
---

- The table is made by a program from one file of the benchmark, `best.json`. The rule for on and off is in the benchmark and nowhere else.
- A tool is a text file plus the unchanged original program. The table is a text file that only says on or off. Neither needs a new build.

The table names functions such as `rtk.git-log`. A line counts only when the installed tool has the version and the hash that were measured. So a table can never bring in a program. The worst thing a wrong table can do is to switch on a function of a tool that you installed yourself.

## One command makes them again

Nobody writes a table by hand. New results make the table, the tables of these pages and the pictures again, with one command:

```sh
./tables/renew.sh PATH/ai-tool-bench/results
```

## New results

```sh
setsuzoku update PATH/ai-tool-bench/results
```

This reads `best.json`, makes the table, prints what goes on and off and why, and installs it. `--look` stops after printing. Without news nothing is written. A session that runs keeps its choices, and the next one gets the new ones. `back` undoes it.

A file that is broken, has another form or holds one row twice changes nothing. A file with invented numbers is refused without `--invented`. `tests/choices.rs` walks through three releases with invented numbers: not proven, proven, proof lost. Three sessions that start in between each keep what they started with.

**The program does not fetch a table by itself**, because a table decides which programs run on your computer, and a hash that lies beside the table proves nothing about who made it. A fetch needs a table that the release signs in the step that makes its checksums, the public key inside this program, and a number that never goes down, so that nobody can hand out an old table as a new one.

A result about a tool without a description, such as codemod, has nothing to turn on. The table keeps it in a line `tested`, `update` tells when its verdict changes, and `setsuzoku tested` shows them all. So every new verdict arrives with new results, and without new code.

## Read them

- [tables/today.tsv](https://github.com/versatile-sh/setsuzoku/blob/main/tables/today.tsv): the table in use
- [The form of the table](https://github.com/versatile-sh/setsuzoku/blob/main/spec/README.md#the-table)
- [All results, also the bad ones](https://github.com/versatile-sh/setsuzoku/blob/main/docs/TABLES.md)
- [The tests behind them](https://bench.versatile.sh), and [the files of those tests](https://github.com/versatile-sh/ai-tool-bench)
