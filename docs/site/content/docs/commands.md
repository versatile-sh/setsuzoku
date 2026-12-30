---
title: "Commands"
seoTitle: "Every command and what it does · Setsuzoku"
description: "Every command of setsuzoku in the words of the program itself: set it up, see what is on, change it, paste shorter text and undo."
updated: "2026-12-29"
---

This is the text of `setsuzoku --help`, under its first line.

```text
Set up
  start [--yes]               turns on what we recommend: the set of ways that one test measured together. It shows the whole
                              list first, downloads the tools for it, and asks before anything that leaves something out.
                              `back` takes all of it back. --yes asks nothing and leaves out what would need a question

See
  list                        every function: on or off, and why
  explain -- COMMAND          what would happen with this command, and why
  waiting                     ways that made whole jobs cheaper and leave something out: the saving, the loss, the proof
  sentences                   the proven sentences for your own instructions, and nothing else; you put them there
  tested                      what the benchmark says about tools that are not installed here; nothing calls them
  log                         the changes so far

What was counted
  gain [--json]               a few lines: today and in all, how much shorter, and which way did not help
  gain --line                 one very short line about today, for a status line; nothing when nothing was counted
  page                        writes and opens one page: every tool, what is on, the command that changes it, and what got
                              shorter on this computer
  ledger off|on|clear         stop counting, count again, or forget what was counted; nothing is ever sent anywhere

Start Claude Code
  claude [WORDS]              starts claude with your words as they are. If a function for it is on, some built-in tools are
                              left out. A tool that you name stays, and with --settings, --tools or --agents nothing is left out

Text that you hand over
  paste [FILE]                prints a web page, JSON, JavaScript or a log shorter, if whole jobs with such a pasted text were
                              proven cheaper and as good; else byte for byte as it was. Without FILE it reads the standard input
  paste --clipboard           the same with the text in your clipboard
  ... --as KIND               says what the text is, when its name does not: html, json, log, js, ts or text
  ... --by WAY                takes this way, whatever the page holds: a way such as page.pasted-page, or its tool

Tools
  unit add FILE [--from PATH] install a tool from its description; its download is checked by its hash.
                              A plain name, such as jq, takes the description that came with this program
  unit remove NAME            take a tool away

Choices
  update SOURCE [--look]      make the table again from new results of ai-tool-bench, show what changes, and use it;
                              SOURCE is the folder with the results or the file best.json; --look changes nothing
  table use [FILE]            use this table from the next session on; without FILE the one that came with this program
  table compare FILE          what this table would change
  switch FUNCTION on|off|auto overrule the table for one function
  policy proven|commands      how much proof a way needs before it is on. proven: it was also tested in whole jobs, without
                              harm, and this is the normal state. commands: it is proven shorter on its command and loses nothing
  accept 'FUNCTION: LOSS'     turn on a way that is waiting; you repeat its loss, and `waiting` prints the whole line
  accept --not FUNCTION       take that yes back
  back                        undo the last change
  renew                       look at the installed programs again, after an update of the computer
  off | on                    stop everything at once, or allow it again

Claude Code
  setup [--yes] [--anyway]    show the change of the settings; --yes makes it
  removal [--yes]             show how to take it back; --yes does it

For programs
  run [--plan HASH] -- COMMAND
  hook after|start|prompt|skill|asked|before
  map make MANIFEST PROJECT   makes the map of a project, in the background
  map ask NAME WORDS          a question to the map, from the shell of Claude
  table make SOURCE --units DIR
  table short FILE [--json]   everything that was tested, in four states with one short reason each
  table page FILE             the tables of the README, from a table of choices
  table today FILE            the numbers of docs/DESIGN.md, from a table of choices
  decide PLAN -- COMMAND      the decision alone
  copy                        the copying alone
```
