# Graphify: a map for two kinds of question

**State: on for two kinds of question, off for "who calls this?".** It counts once you have added the tool (`setsuzoku unit add units/graphify.toml`, which needs Docker) and run `setsuzoku setup`. This page says what Setsuzoku does with [Graphify](https://github.com/Graphify-Labs/graphify) 0.9.133, what that costs a person, and how to stop it.

## What is proven

Graphify makes a map of a code base: which function calls which. Claude asks the map in place of many searches. We tested the way that Setsuzoku calls it, on 15 code bases, against Claude without any tool. The numbers come from a first judging on 25 December 2026, and their pages are not published yet.

| Kind of question | Whole jobs cost, all added up | A typical one | Right answers, with it and without | State |
|---|---|---|---|---|
| What breaks when a function changes, and how one function reaches another, together | 14% less | 15% less | 109 and 96 of 120 | on |
| Who calls a function | 4% less, not proven | 4% less, not proven | 112 and 113 of 120 | off |
| Everything else | not tested | not tested | not tested | off |

**The program cannot tell the two kinds of question apart.** Claude decides, after the words below. In the test of "who calls this?" the words did not name that kind, and Claude still asked the map in 106 of 120 sessions. So "off" means that Claude is not told to ask for it, not that it never does. No harm is shown, and no saving is proven. The program does not refuse such a question, because nobody has tested that.

## How Claude gets to know of the map

**Claude decides, and no list of words.** At the start of a session in code it reads this, and nothing else:

> This code has a map of its calls. Ask it before you search, but only for what breaks when a function changes, so its callers and theirs (`graphify callers NAME --depth 2`), and how one function reaches another (`graphify chain FROM TO`). For everything else search as usual.

A function that is off is not named there. If none is on, Claude reads nothing. The notes that Graphify writes at a search or a read, and its skill `/graphify`, are not installed. The map lies in the folder of Setsuzoku, not in the project.

**Our test is not your computer in every point.** A session of the test was a container already, so Graphify ran without a container of its own, and the project could be written. The map was ready before each session. So the numbers are about the second question in a project, not the first, and they say nothing about time.

**Where Claude reads them:** only in a git repository that has a file in one of the languages of our test: Go, JavaScript, Python, Rust or TypeScript. Every other folder pays nothing.

**We first had a rule of words, and it failed.** It looked for phrases such as "who calls it, and who calls those" in each question. It found 88 of the 92 questions that we had before us when we wrote it. Then other people's words came: it found 9 of 64. A longer list would only have fitted those 64, so the rule is gone.

## When the map is made

1. **Not before Claude asks it.** A project where nobody has such a question gets no map.
2. **Then in the background.** The question waits for at most three seconds. If the map is not ready, Claude reads "The map is not ready yet, so search the code itself", and the next question can use the map.
3. **Again when the code has changed.** Before each answer Setsuzoku compares the state of all files that git knows, and of new files. An old map never answers. A project that was only copied or moved to the same place keeps its map, because the files are the same.

**It is always made from nothing.** Graphify can also renew a map. We deleted one file and added one function in two projects: the renewed maps lacked 5 and 54 of the connections that a new map has. Two new maps were the same to the byte. Renewing took as long as making.

## What it costs

**The words** are in every session with code, also when Claude never asks the map: 270 characters, about 60 tokens by [the counter of our benchmark](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/TOKENS-AND-PRICE.md), which is not the one of Claude.

**The map** costs no tokens, because it is made from the code alone, without a model. It costs time, processor and disk.

| Code base | Lines of code | Processor time | Most memory | Disk |
|---|---|---|---|---|
| whisper | 4,295 | 8 s | 129 MB | 1 MB |
| dive | 19,793 | 10 s | 125 MB | 7 MB |
| vue | 74,871 | 20 s | 307 MB | 5 MB |
| tauri | 130,926 | 29 s | 526 MB | 29 MB |
| hugo | 303,094 | 56 s | 960 MB | 61 MB |

One run each, on 24 December 2026, with four processors, on a computer that was busy with other work. The time on the clock is not here yet, because it needs a quiet computer.

- **The tool itself** takes 161 MB, and its container about 180 MB more.
- **Each question to the map** starts Graphify once. That took 0.6 to 1.2 seconds, and a container about 0.4 seconds more, on the same busy computer. A whole answer in our first test took 13 seconds.
- **Searches, reads and prompts** start nothing. Setsuzoku has no hook there.

## When something is not right

The answer is always the original way: Claude searches the code itself.

| What happens | What Setsuzoku does |
|---|---|
| The map is older than the code, also because Claude changed it | makes a new one at the next question to the map |
| Making the map fails, or takes longer than ten minutes | keeps the reason for `list`, tells the next sessions nothing, and tries again only after the code has changed |
| Docker or the description of the tool changed | nothing. Claude hears of no map |
| A file of Graphify has another hash | makes no map with it |
| The folder is no git repository | nothing. We tested only such projects |
| The project already has `graphify-out/` | nothing. Then you use Graphify yourself, and it stays as you set it up |

## What it may touch

- **Your project is only read.** The container gets it read-only, has no network and runs as you. The map lies in the folder of Setsuzoku.
- **Your own Graphify is left alone.** Setsuzoku runs only its own copy, whose hash is pinned, in the container. Calling the one that you have installed is not built yet.
- **Claude can only ask the map.** In its shell our `graphify` answers questions such as `callers` and `chain`. Any other command, such as `graphify install`, goes to your own copy, if you have one.
- **Claude Code still asks you** before it runs `graphify`, as before any command that you have not allowed. In our test nobody was asked, because every command was allowed.

## How to stop it

| You want | You type |
|---|---|
| to stop one kind of question | `setsuzoku switch graphify.what-breaks off` |
| to stop everything | `setsuzoku off` |
| to take the tool and all its maps away | `setsuzoku unit remove graphify` |

`off` counts at once, also in a session that runs. A switch counts from the next session on.

## What the test did not cover

- The first question in a project, where the map is not made yet.
- The time until an answer, and the time to make the map on a quiet computer.
- Jobs that change code. Every job of the test was a question.
