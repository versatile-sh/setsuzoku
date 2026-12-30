---
title: "Setup and removal"
seoTitle: "Add Setsuzoku to Claude Code, and remove it · Setsuzoku"
description: "setsuzoku setup shows the change to your Claude Code settings before it makes it. One command takes it back, byte for byte."
updated: "2026-12-29"
---

## With Claude Code

```sh
setsuzoku setup          # shows the change of your settings, writes nothing
setsuzoku setup --yes    # makes it
setsuzoku removal --yes  # takes it back, byte for byte
```

The plugin brings the hooks, so `setsuzoku start` is the only command that you need. With another install, `setsuzoku setup` shows the change of your settings, and `setsuzoku setup --yes` makes it. The setup writes two hooks: one at the start of a session, one after each Bash command.

## Take it back

`setsuzoku removal --yes` takes the hooks out. If somebody changed the file since, only our hooks go away. With Homebrew, run it **before** `brew uninstall`, because Homebrew cannot do that for you.

`setsuzoku back` undoes the last change, and `setsuzoku off` stops everything at once.

## Where things stay

Units, tables and plans live in `~/.setsuzoku`, or in `~/.local/share/setsuzoku` when an earlier version made that folder; `SETSUZOKU_HOME` names another one. The ledger of calls and its page live there too. Tables and plans are named by their SHA-256 and never change. A session of Claude Code gets the plan of the moment when it starts, and keeps it. "Back" points to the state before. "Off" is a file that every call looks for, so it counts at once, also in sessions that run.
