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

In the test Graphify wrote its words into the project. Setsuzoku writes nothing there. It hands over the same words at the moment of the question.

| | In our test | With Setsuzoku |
|---|---|---|
| The rules, 1,700 characters | in `CLAUDE.md` of the project, in every session | word for word, beside the question that fits, once in a session |
| The notes at a search or a read, at most five | from Graphify itself | from Graphify itself, only while Claude answers such a question |
| The skill `/graphify` | in the list of skills | not there. It can read documents with a model, and that costs tokens |
| The place of the map | `graphify-out/` in the project | in the folder of Setsuzoku. The words name that place, as Graphify's own notes do |

**So this is not exactly what was tested.** The words stand in another place, and two texts about the skill are missing. The container also has no git, so the map does not say from which commit it was made. That is why it stays off until our own recording has tested this way.

**Which question fits is decided by words**, such as "who calls it, and who calls those" or "which functions are in between". The question must also name something from code. No model is asked. On the 1,150 questions of the benchmark the rule finds 88 of the 92 that fit and takes none of the other 1,058. We wrote the rule with these questions before us, so this does not prove how it does on yours. When it misses one, everything goes as without Setsuzoku.

## When the map is made

1. **Not before the first question that fits.** A project where nobody asks such a question gets no map.
2. **Then in the background.** Setsuzoku waits for at most three seconds. If the map is not ready, this question is answered in the original way, and the next one can use the map.
3. **Again when the code has changed.** Before each question that fits, Setsuzoku compares the state of all files that git knows, and of new files. That takes about 0.02 seconds for 261 files.

**It is always made from nothing.** Graphify can also renew a map. We deleted one file and added one function in two projects: the renewed maps lacked 5 and 54 of the connections that a new map has. Two new maps were the same to the byte. Renewing took as long as making.

## What it costs

No tokens and no money, because the map is made from the code alone, without a model. It costs time, processor and disk.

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
- **Each search and each read before the fifth note** waits until Graphify has said its note, or that it has none. That is one more start of Graphify. With dive it took 2.5 to 4.5 seconds on a very busy computer.
- **Every other prompt** starts Setsuzoku once, which looks at the words and stops.

## When something is not right

The answer is always the original way. Claude then hears nothing of a map.

| What happens | What Setsuzoku does |
|---|---|
| The map is older than the code | makes a new one, and gives no words before it is ready |
| The code changes while Claude works | Claude's next question to the map gets "the map is older than the code, so search the code itself" |
| Making the map fails, or takes longer than ten minutes | keeps the reason for `list`, and tries again only after the code has changed |
| Docker does not run, or a file of the tool has another hash | nothing |
| The folder is no git repository | nothing. We tested only such projects |
| The project already has `graphify-out/` | nothing. Then you use Graphify yourself, and it stays as you set it up |

## What it may touch

- **Your project is only read.** The container gets it read-only, has no network and runs as you. The map lies in the folder of Setsuzoku.
- **Your own Graphify is left alone.** Setsuzoku runs only its own copy, whose hash is pinned, in the container. Calling the one that you have installed is not built yet.
- **Claude can only ask the map.** In its shell `graphify` answers the commands that the rules name. It installs nothing, clones nothing and calls no model.
- **Claude Code still asks you** before it runs `graphify`, as before any command that you have not allowed. It may also ask before it reads the folder of the map. In our test nobody was asked, because every command was allowed.

## How to stop it

| You want | You type |
|---|---|
| to stop one kind of question | `setsuzoku switch graphify.what-breaks off` |
| to stop everything | `setsuzoku off` |
| to take the tool and all its maps away | `setsuzoku unit remove graphify` |

`off` counts at once, also in a session that runs. A switch counts from the next session on.

## Before it is on for anybody

1. The missing times on the clock stand in the table above.
2. A recording with Setsuzoku as one more side shows that an answer is still cheaper and still as good. It uses questions and code bases that this rule has never seen.
