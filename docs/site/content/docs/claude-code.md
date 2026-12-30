---
title: "With Claude Code"
seoTitle: "How the Claude Code hooks work · Setsuzoku"
description: "Your command always runs first, unchanged and under your own rules. Claude reads a shorter text after it only where a tool is proven for it."
updated: "2026-12-29"
---

Your command always runs first, unchanged, under your own rules. If a tool is proven for it, Claude then reads the shorter text of the tool. So no new question about permission comes up. Commands with a pipe, a variable or a star, and several commands in one line, are left alone, unless you turn on `joined.lines`. Today no tool is on for a command by itself, so this counts for the ways that you turn on. A running session keeps its choices; a change counts from the next one.

## How the hooks work

The command of the agent always runs first, untouched, under the rules of the user. Then the hook looks at it. If a function is on for this command, the tool runs, and Claude reads the shorter text in place of the original (`updatedToolOutput`). So:

- **No new question can come up, and no rule is passed by.** Claude Code judges the original command, because nothing changed it. A forbidden command never runs, and then the hook is not called.
- **The original is always there.** If the tool fails, takes too long, writes an error or gives a text that is not shorter, the original output stays.
- A function of the kind `instead` runs the work a second time, inside the tool. That is allowed only for commands that read and change nothing. A command that took more than one second is left alone. A `filter` reads what is there already, so the output of a test run of ten minutes can become shorter too.
- The tool and its way back together get five seconds after a command. Then the original stays.
- A filter that reads the file itself first checks that the file still holds what the command printed.
- An output that is cut, stored in a file, stopped, an image, or that carries a field we do not know stays as it is.
- The tool runs as a hook. If the user has Bash in a sandbox, the hook is outside of it, like every hook.

**The output of a command that failed cannot become shorter.** After another exit code than 0 Claude Code calls a different hook, `PostToolUseFailure`. We tried it on 24 December 2026 with the real Claude Code 2.1.355 and a played model, in a container without a network. A small program printed two lines and ended with 0 or with 1. After each command a hook gave back a shorter output, once as an object and once as plain text. After exit code 0 Claude read the short form. After exit code 1 it read `Exit code 1` and the two original lines, in both cases. So a way for the output of tests can help with a run that passed, and with a text that a person hands to `paste`. A failing run comes through unchanged. Changing the command first would get around it, and the next paragraph says why we do not do that.

## Why the command is not changed

The first form of this program changed the command before it ran. It lost for a reason that we measured: a changed command is judged anew. `wc -l text` needs no permission in the normal mode, and the same command behind a wrapper does. And with `--disallowedTools "Bash(wc:*)"` the changed `wc` ran, although the user had forbidden it. That form could help only users who allow every command, and it had to guess the rules of the others.

## Start Claude Code with fewer tools

**Start Claude Code without tools that you do not need:** Claude Code sends the description of each built-in tool with every session. `setsuzoku claude` starts it with your words as they are, and can shorten this in two ways. We tried both in 41 jobs, 142 sessions for each way and 142 without one. A skill or a setting of your own stays as it is, and until you choose a way the command is plain `claude`. A tool that you name on the command line always stays. If you like it: `alias claude='setsuzoku claude'`.

- **Only Bash, Edit, Read and Write: your choice.** Whole jobs cost 29% less in total, and 134 of 142 were right against 131. Right after another session, when Claude Code finds a part of its start in the cache, it is 13% less. You give up helpers, skills, web pages and the search for more tools, and the tools of MCP servers are all described at the start. These jobs cannot show what you would miss. `setsuzoku waiting` shows the line that turns it on.
- **Without four unused tools, and the built-in skills listed by name: off.** Whole jobs cost 22% less in total, and 130 of 142 were right against 131. That can be chance, but for a way of our own one right job fewer is enough to leave it off.
