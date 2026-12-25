# Graphify: a map for two kinds of question

**State: built, and off for everybody.** Graphify won in whole jobs; our way of calling it is not tested yet. This page says what Setsuzoku does with [Graphify](https://github.com/Graphify-Labs/graphify) 0.9.133, what that costs a person, and how to stop it.

## What is proven

Graphify makes a map of a code base: which function calls which. Claude asks the map in place of many searches. In [our test of whole jobs](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/graphify-sessions.md) an answer cost 14.7% less, and no fewer answers were right.

| Kind of question | Price of an answer | After our own test |
|---|---|---|
| What breaks when a function changes: its callers, and their callers | 16% less | on, if it wins again |
| How one function reaches another | 17.5% less | on, if it wins again |
| Who calls a function | 11.1% less, not proven alone | off |
| Everything else | not tested | off |

**The saving is small in money.** An answer cost 12.3 cents without the map and 10.5 cents with it. The time until the answer was the same within what we can prove. The map was made before the clock started, so its time is not in these numbers.

## How Claude gets to know of the map

**Claude decides, and no list of words.** At the start of a session in code it reads this, and nothing else:

> This code has a map of its calls. Ask it before you search, but only for what breaks when a function changes, so its callers and theirs (`graphify callers NAME --depth 2`), and how one function reaches another (`graphify chain FROM TO`). For everything else search as usual.

A function that is off is not named there. If none is on, Claude reads nothing.

| | In our test | With Setsuzoku |
|---|---|---|
| What Claude reads | 1,700 characters of Graphify, in `CLAUDE.md` of the project | our own 270 characters, from the hook at the start |
| The notes of Graphify at a search or a read, at most five | yes | no |
| The skill `/graphify` | in the list of skills | not there. It can read documents with a model, and that costs tokens |
| The place of the map | `graphify-out/` in the project | in the folder of Setsuzoku |

**So this is not what was tested.** The words are fewer and they are ours. The container also has no git, so the map does not say from which commit it was made. That is why it stays off until our own recording has tested this way. If the recording does not prove it, it stays off. Setsuzoku only decides when Graphify is asked. We do not change its map or its answers.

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
- **Each question to the map** starts Graphify once. That took 0.6 to 1.2 seconds, and a container about 0.4 seconds more, on the same busy computer. A whole answer in our test took 13 seconds.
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

## Before it is on for anybody

1. The missing times on the clock stand in the table above.
2. A recording with Setsuzoku as one more side shows that an answer is still cheaper and still as good. It uses 15 other code bases and 60 questions, each asked in two ways. We did not read them before.
3. The same recording shows that the words do no harm where the map is not meant: 60 questions of the kind "who calls it?".
