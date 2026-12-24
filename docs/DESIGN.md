# Design

State: 24 December 2026. The name `ai-tool-select` is a working name.

## In short

- The program is a wrapper. It looks at one command, asks a local table whether a tool is proven for it, and then calls that tool unchanged. In every other case it becomes the original command.
- A tool is a text file plus the unchanged original program. The table is a text file that only says on or off. Neither needs a new build.
- **Today 0 of 23 functions are on.** No published result of ai-tool-bench proves a win, so the right answer is to change nothing.
- "Best in every case" is a claim that nobody can promise in advance. Our own checks show ways in which it fails. This page says what has to be measured before we may say it.

## Parts

| Part | Knows | Does not know |
| --- | --- | --- |
| Unit, `units/*.toml` | where a tool comes from, its hash, its licence, the exact call for each function | whether it is good |
| Table, `tables/*.tsv` | on or off for each function, with the test, the number of examples and the reason | any command, path or address |
| Plan | the functions that are on, installed and unchanged | anything else |
| `src/plan.rs` | how to read a plan and choose | files and processes |
| `src/run.rs` | how to start programs and hand on bytes, exit codes and signals | tables and tools |
| `src/claude.rs` | the hooks and the settings of Claude Code | everything about tools |

The table names functions such as `rtk.git-log`. A line counts only when the installed tool has the version and the hash that were measured. So a table can never bring in a program. The worst thing a wrong table can do is to switch on a function of a tool that you installed yourself.

Units, tables and plans live in `~/.local/share/ai-tool-select`. Tables and plans are named by their SHA-256 and never change. A session of Claude Code gets the plan of the moment when it starts, and keeps it. "Back" points to the state before. "Off" is a file that every call looks for, so it counts at once, also in sessions that run.

## The form, and the forms that lost

| Way to plug in a tool | New build | Result |
| --- | --- | --- |
| **Text file, tool as its own process** | no | chosen: the tool stays the original program |
| One script for each tool, as asdf does | no | works too, but adds one more process and one more place for mistakes |
| WebAssembly | no | the tools are native programs or Node scripts, so they would have to change to run there |
| Shared library | no | the tools do not offer one that fits, and foreign code would run inside our process |
| Code inside our program | yes | every new tool needs a release from us |

| Way to change the choice | Result |
| --- | --- |
| **Local files named by their hash, and a pointer** | chosen: works offline, goes back in one step, and old sessions keep theirs |
| Table inside the program | every change needs a release |
| Service on a server | needs the network for a local question, and tells somebody what you run |
| Program that stays in memory | more to go wrong, and nothing here needs it |

Read for this on 24 December 2026: the page on shims of [mise](https://mise.jdx.dev/dev-tools/shims.html) (each call of a shim pays for the lookup again, so ours reads one small file), the plugin page of [asdf](https://asdf-vm.com/plugins/create.html), the provider specification of [OpenFeature](https://openfeature.dev/specification/sections/providers) (an error gives the default answer, as here), and [The Update Framework](https://theupdateframework.github.io/specification/latest/) 1.0.37 (for the part that comes later). We found no numbers for the start of WebAssembly programs and did not measure it.

## What the wrapper promises

1. **Nothing chosen means nothing changed.** The wrapper replaces itself with the original command (`execve`). The process number, the open files, the order of output and errors, the signals and the exit code are those of the command, because it is the command.
2. **A tool that answers gives its own bytes.** Output, errors and exit code are passed on as they came. Output and errors that go to two places can reach them in another order.
3. **A tool that fails was never there.** A wrong exit code, a crash, too much time or too much output throws away what the tool said, and the original runs. So a tool may stand in for a command only if its description says that the command reads and changes nothing.
4. **Broken means pass through.** A plan with one different byte, a tool file that changed, an unknown flag, two functions for one situation, a session that we did not see start: in each case the original runs.

A function works in one of three ways. `instead`: the tool runs in place of the command. `filter`: the command runs, and the tool reads its output. `session`: the tool speaks once, when a session starts.

A filter gets the output only if the command ended with exit code 0 and the output has the kind and size that were measured. If the command takes longer than two seconds, its output flows on unchanged.

Where the wrapper can be noticed:

- If a tool fails, the user waits for the tool and then for the original.
- A filter gives the output at the end of the command and not bit by bit, for at most two seconds.
- When somebody sends a signal to the whole group of processes, a tool can get it twice. Signals from the terminal come once.
- A changed command is started without the shell, so an alias or a shell function with the same name does not count.
- A line with a pipe, a variable or a star would need a whole shell. Such lines are left alone. That covers many real commands; how many is not measured.
- The "kind of request" is not looked at, because no test measures it yet.
- A file that was changed on purpose without a trace in size, times and number is not noticed in a call. `list` and `renew` read the whole file and notice it.

## Claude Code

The setup writes two hooks into the settings: one at the start of a session, one before each Bash command. It shows the change first. Taking it back gives the old bytes back. If somebody changed the file since, only our two hooks go away.

What we learned from the real program (2.1.357, in a container without network, with a scripted model, so no model was asked):

- **A changed command is judged anew.** `wc -l text` needs no permission in the normal mode. The same command behind a wrapper does, and without a person it is refused. So the hook changes a command only if the mode asks no questions (`bypassPermissions`), or if the settings allow all of Bash. A rule to forbid or to ask that may be about the command keeps the wrapper away too. The wrapper never answers a question about permission.
- **A hook is not told about every rule.** We tried it: with `--disallowedTools "Bash(wc:*)"` the changed `wc` ran, although the user had forbidden it. Now the hook looks at the command line of Claude Code and stays away when it holds such rules. A rule that a person adds while the session runs, or a rule inside a plugin or an agent, stays unseen. **This gap is open**, and it is the main reason to move to the other hook described below.
- The beginning of the talk (system text and tools) is the same with and without the setup, so the setup does not disturb the stored beginning that makes later requests cheaper.
- A new table in the middle of a session changes nothing in that session.

A better place for filters is the hook after a command. There the original command runs with its original permissions, and the hook replaces what the model reads. The documentation of Claude Code describes it (`updatedToolOutput`). It is the first thing to build next.

## Is one wrapper "best in every case"?

The idea: if we know the best tool for each thing, a wrapper that picks it must win everywhere. Four things stand against it.

**1. Choosing and proving on the same jobs.** The best of many tools looks good by luck. `examples/claims.rs` plays this with tools that do nothing at all, on 9 libraries, with costs that differ by about 25% from one library to the next (an assumption):

| Useless tools | The best one seems to change cost by | The same tool on 9 new libraries | At least one passes a 5% test |
| ---: | ---: | ---: | ---: |
| 1 | 0% | 0% | 5% |
| 3 | -7% | 0% | 14% |
| 8 | -11% | 0% | 34% |
| 23 | -15% | 0% | 69% |

With 23 functions, a win of 15% can be nothing. In our published results on output size the danger is small, because the tools differ much there. We chose the smallest output in one half of the examples and looked at the other half: the number moved by at most two points, but in up to 24% of the cuts the other half would have chosen another way. For the cost of whole jobs we expect smaller differences and more luck. So **a choice must be confirmed on jobs that nobody used to choose.**

**2. Tools disturb each other.** We chained real tools on real files (`bench/together.sh`):

| Together | Result |
| --- | --- |
| difftastic and rtk on one `git diff` | only the word `Changes:` and exit code 0. The whole change is gone, and nothing says so |
| toon, then `jq -c` | `jq` stops with an error |
| esbuild, then the outline of ast-grep | 953 bytes in place of 145 |
| `jq -c`, then toon | the same size as toon alone |

So two gains do not add up, and a pair can lose everything without an error. The wrapper uses at most one tool for one situation, and one tool at the start of a session. A tool for the start of a session and one for commands can still meet; that pair needs its own test.

**3. The stored beginning.** A change of the beginning of the talk makes the provider of the model read it again at full price. We checked that the setup does not change it. Text from a tool at the start of a session comes after it, and costs what its own words cost.

**4. The wrapper costs time.** Every simple command pays for the hook, also when nothing is chosen. Numbers are below.

And there is a limit that no test removes: "every case" has no end. The most we could ever say is "not worse than each single tool in each kind of job that we measured, within a margin".

## The rule for "on"

`ai-tool-select table make` applies it. A function is on only if all of this holds:

1. A test of ai-tool-bench measured this function, in this version, with this hash. A test about many commands does not count for one of them.
2. Quality is **held** in every measure of the test. "Not proven worse" is not enough.
3. The saving is proven against no tool, with at least 6 examples that do not resemble each other, and it does not hang on one example.
4. It is also better than the simplest other way in the test, if that way holds quality too.
5. A model did whole jobs in the test. Without a model, a function is at most a candidate, and a candidate is off.
6. A second test with other libraries, which nobody used to choose, says the same.

Today's table, `tables/2026-12-24.tsv`, comes from the published results at commit `94d9a8b`:

| Functions | Why off |
| --- | --- |
| rtk, 11 functions | one independent example for each command, and 6 are needed |
| esbuild 2, difftastic 2, ast-grep, html-to-markdown | quality is not proven to hold: information is missing |
| toon | `jq -c` saves too, and toon is not proven better |
| `jq -c` | a candidate: 19.3% fewer tokens with quality held, but no model was asked |
| caveman 3, ponytail | the benchmark measures the whole plugin, not only its start text |

**What the benchmark needs so that anything can ever be on:** one test for each function, with 6 or more independent examples, and a second set of libraries that stays closed until the choice is made.

## The benchmark of the wrapper (not built)

Written down now, before there is a result.

- **Sides:** no tool; the wrapper with an empty table (shows its own cost); the wrapper with the real table; each single tool alone.
- **Jobs:** only libraries that were used for no choice.
- **First question:** does the wrapper lower the cost of a job against no tool, with quality held? Quality counts as held if a loss of 10 points or more is excluded. If several functions are confirmed in one round, the limits are corrected for their number (Holm).
- **Second question, "best in every case":** for each single tool and each kind of job, a loss against that tool of more than the margin is excluded. All of these must hold. If one fails, we do not say it.
- **Third question:** the wrapper with an empty table is not slower and not dearer than no tool, beyond the margin.
- **Size:** with differences of about 25% between libraries (an assumption; the running benchmark will give the real number), a margin of 10% needs about 43 libraries, and 5% about 162. With six sides and one job each, that is 258 and 972 sessions. At $0.14 for a session, the average list price of our sessions so far, that is about $36 and $136, before repeats.

## Time and weight

**The table is provisional and must not be quoted.** The computer was busy (load 116 on 16 threads). `bench/weight.sh` measures the wrapper and every tool on the same inputs. It refuses to start while programs wait for a processor more than 10% of the time.

| 400 rounds, changing order | Added time, median | Memory |
| --- | ---: | ---: |
| wrapper, nothing matches | +1 ms | 2.6 MB |
| one shell script for each tool in between | +3 ms | 4.1 MB |
| wrapper with a filter that only copies | +4 ms | 2.8 MB |
| one Node script for each tool in between | +58 ms | 47 MB |

The aim is less than 10 ms for each call.

**The weight of each tool is not measured yet**, for the same reason. The words are fixed now: added time below 0.1 seconds is "not noticeable", up to 1 second "noticeable", above that "slow". Size on disk does not depend on the load: toon 0.1 MB (and it needs Node), jq 2.2 MB, html-to-markdown 4.6 MB, esbuild 11 MB, ponytail 13 MB, rtk 14 MB, caveman 32 MB, ast-grep 56 MB, difftastic 87 MB. The wrapper has about 1 MB.

## Rust and Rattle

The wrapper is written in Rust. The owner also wants the two small parts, the decision and the copying of bytes, in [Rattle](https://github.com/anthropics/rattle), a language whose programs come with proofs. Read at commit `3237c149`:

- **A whole wrapper in Rattle is not possible today.** Its guide says that a program "can't start a process" (`rattle/docs/GUIDE.md`, line 278, and `rattle/docs/REFERENCE.md`, line 521). The rules for system calls refuse `fork`, `execve` and `wait4` (`rattle/logic/linux/calls/src/Calls.antt`, about lines 551 to 554). Calling C code for it would enter as an unproven assumption.
- Its compiler has to be built from the source in several stages. The second of five is the first that can prove a user program. The later ones make the compiler faster and check that it can build itself. No stage checks the proofs about the compiler, so the compiler has to be trusted.
- `spec/README.md` describes the two parts, and `tests/shared.rs` tests any program against it. The Rust program passes. The Rattle program is not written: its compiler is not built yet, because the recordings of the benchmark come first.

## Licences

We copy no code of a tool. `unit add` fetches the original from its own address and checks the hash. So the licence of a tool counts between its authors and the person who installs it.

| Tool | Licence | A unit today |
| --- | --- | --- |
| rtk 1.4.0 | Apache-2.0 | yes |
| toon 4.4.0, esbuild 0.28.2, ast-grep 0.51.4, html-to-markdown 2.5.3, difftastic 0.72.0 | MIT | yes |
| jq 1.8.1 | MIT, with parts under other free licences | yes, as the simplest other way |
| caveman 5.1.0 | Apache-2.0; its name must not be used to suggest support | the text at the start only |
| ponytail 5.4.0 | MIT | the text at the start only |
| yek | MIT | no: it replaces a line with an inner command, which the wrapper leaves alone |
| Graphify | Apache-2.0 | no: it first builds a map of the project, which is not one command |
| comby, codemod | Apache-2.0 | no: they change files, so the original cannot run again after a failure |

For the same reason the functions of rtk for test output are not in the unit: a test run is not only reading. The parts of rtk that shorten `head` and `tail` need a rewritten number, which a description cannot say.

Our program uses only libraries with free licences (MIT, Apache-2.0, Zlib and the like). `build.sh` builds it with musl, which is MIT. A static build with glibc would put LGPL code into our file, so do not ship one.

## Later

Not built. Sizes are a guess: small is under 200 lines, medium under 800.

| What | Where it goes | Size |
| --- | --- | --- |
| Filters in the hook after a command, which removes the question of permission | `src/claude.rs`; the choice and the filter stay | small |
| Fetching tables, with a signature | a new step before `table use`, which stays the only way in. From The Update Framework: a version number never goes down, a table has an end date, the last good one stays when anything is wrong | medium, and somebody has to guard a key |
| Automatic updates | a timer that calls the same step; needs a way to say no | small |
| Going back over the network | a new table with a higher number and the old content | none, once tables are signed |
| Against switches that go to and fro | in `table make`: a function goes on only when confirmed. It goes off when quality is lost, or when two releases in a row no longer prove the win | small |
| The benchmark of the wrapper | in ai-tool-bench, as sides of its test with whole jobs | medium, plus the cost above |
| Other agents than Claude Code | a file beside `src/claude.rs` | small for each |

## Decisions for the owner

1. **The name.**
2. **Permissions.** Today the wrapper acts only where no question can come up. That is safe, and for many users it means never. The way out is the hook after a command.
3. **One test for each function** in the benchmark, and libraries that stay closed for the choice. Without this the table stays empty.
4. **May a user switch on a function that is not proven?** Today yes, and the list says "switched on by you".
5. **Off counts at once,** also in the middle of a session. Every other change waits for the next session.
6. **jq as a unit.** It is no AI tool, but it is the simplest way that toon has to beat.
7. **Rattle:** build its compiler after the recordings, or leave it at the finding above.
