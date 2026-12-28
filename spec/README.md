<a id="the-two-small-parts-exactly"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/assets/section-spec-the-two-small-parts-exactly-dark.svg">
  <img src="../docs/assets/section-spec-the-two-small-parts-exactly-light.svg" alt="The two small parts, exactly" width="100%">
</picture>

This page describes the two parts that carry the promise of the project: the **decision** and the **copying of bytes**. It also holds the form of the two files, the plan and the table. Any program that follows this page can be tested with the same files. The tests are in `tests/shared.rs`. Set `OTHER_PROGRAM` to test another program.

<a id="commands-under-test"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/assets/section-spec-commands-under-test-dark.svg">
  <img src="../docs/assets/section-spec-commands-under-test-light.svg" alt="Commands under test" width="100%">
</picture>

| Command | What it does |
| --- | --- |
| `PROGRAM decide PLAN -- WORD...` | prints the name of the chosen function, or `pass through`, and a new line |
| `PROGRAM copy` | writes everything from standard input to standard output |

Both end with exit code 0.

<a id="the-plan"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/assets/section-spec-the-plan-dark.svg">
  <img src="../docs/assets/section-spec-the-plan-light.svg" alt="The plan" width="100%">
</picture>

A plan is a text file. Fields are separated by one tab. Lines end with one new line, the last line too.

```
choice-plan	1
table	<version>
function	<name>	<way>	<longest wait in milliseconds>
command	<word>...
flags	<word>...
endings	<word>...
output	<json|html|text>	<smallest size>	<largest size>
exits	<number>...
file	<absolute path>	<size>	<modified>	<changed>	<inode>
env	<name>	<value>
call	<word>...
back	<bytes or json>	<word>...
text	<absolute path>
without	<name of a tool>...
keeps	<name of a tool>...
skills	<name of a skill>...
end	<number of functions>
```

The lines from `function` to `call` come once for each function. After the line `function`, the others may come in any order.

- `way` is `instead`, `filter`, `line`, `session`, `paste`, `question` or `start`.
- `command`, `flags`, `endings`, `output`, `exits`, `call`, `back`, `text`, `without`, `keeps` and `skills` come at most once for a function. `file` and `env` may repeat.
- A word is never empty. A number has 1 to 19 digits and nothing else. An exit code is 0 to 255.
- A path starts with `/`. The name of a variable is not empty and holds no `=`.
- `instead` needs `command` and `exits`, and has no `output`. `filter` needs `command` and `output`. `line` has no `command`, and needs `output`, `back` and the word `{line}` in its `call`. `session` has no `command`. `paste` has no `command` and needs `output`. Each of these needs `call`. `question` has only `file` lines: it is a tool with a map of the project, and the first path is its description. Each way needs at least one `file`.
- A `session` may have `text` in place of `call`. The path is one of its `file` lines, and then it has no `env`. The text of that file is what it says. No other way has `text`.
- `start` needs `without` and a `file`, may have `keeps` and `skills`, and has nothing else. No other way has these three. With `keeps` only these built-in tools are there, and `without` names the known ones that go. `skills` are built-in skills that are listed by name only. A skill is left as it is when the person names it in `skillOverrides` or has one of the same name.
- Only `filter` and `line` have `back`. Its first word says how to compare, and the rest is a call. The call gets the short text on its standard input and nothing else. When its output does not hold the original, the original stays.
  - `bytes`: every byte is the same. White space at the very end does not count.
  - `json`: only where `output` is `json`. Both are valid JSON, and they are the same byte for byte after the white space outside of strings is taken out. So `1.0` is not `1`, `"\u0041"` is not `"A"`, and the order of the keys counts.
- A plan holds at most 256 functions.

**Any other text is a broken plan, and a broken plan chooses nothing.** There is no error message, no guess and no use of the part that could be read.

<a id="the-table"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/assets/section-spec-the-table-dark.svg">
  <img src="../docs/assets/section-spec-the-table-light.svg" alt="The table" width="100%">
</picture>

A table says which function is on, and why. It is a text file with the same rules for fields and lines as a plan. Programs that only want to show it can read `tables/today.json`.

```
choice-table	1
version	<short name>
kind	<measured or invented>
from	<what it was made from>
recorded	<day of the newest recording, such as 2026-12-24, or ->
whole	<the most that shorter commands take off a usual job, in percent, or ->
switch	<function>	<category>	<version of the tool>	<hash>	<on or off>	<test>	<examples>	<reason>	<why>
title	<function>	<name for people>
win	<function>	<command>	<what runs>	<typical change>	<total change>
right	<function>	<test>	<right with it>	<right without it>	<jobs on each side>
loss	<function>	<work>	<what is missing>	<typical change>	<total change>	<examples>	<jobs>	<recording>	<test>
sentence	<name>	<category>	<on or off>	<test>	<examples>	<why>	<text>
tested	<name>	<category or ->	<tool>	<work>	<won or not>	<reason>	<why>
note	<word>...
end	<number of lines from the first switch on>
```

- The first six lines come once and in this order. `title`, `win`, `right` and `loss` follow the `switch` of their function, each at most once.
- `category` is what the person is doing: `Web page`, `Data`, `Code`, `What you paste`, `Start of the conversation`, `What Claude writes` or `Command output`. The order is the one in which people read them. A pasted text belongs to what it holds, so a pasted page is a `Web page`. `tested` has `-` when the program that made the table did not know the kind of work.
- A change is a percentage with its sign, such as `-29.7`. The typical change is below zero.
- `right` counts whole jobs, on both sides out of the same number.
- `note` is for later versions. A program that does not know it keeps it and goes on. So a note may tell something, and it may never decide about a switch.

**Any other text is a broken table, and it is refused as a whole.** The one that was in use stays.

<a id="the-decision"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/assets/section-spec-the-decision-dark.svg">
  <img src="../docs/assets/section-spec-the-decision-light.svg" alt="The decision" width="100%">
</picture>

The input is a plan and the words of one command. A function fits when all of this holds:

1. The command starts with the words of `command`.
2. Each later word that starts with `-` is one of `flags`.
3. If there are `endings`, or if one word of `call` is `{file}`, exactly one later word does not start with `-`.
4. If there are `endings`, that word ends with one of them.

If exactly one function fits, it is chosen. If none or more than one fits, the command passes through.

A function of the way `line` never fits a command. It gets what the shell printed for a whole line, together with that line, when the line ended well, nothing stood on the standard error, no function fits the command, and the plan has exactly one such function. The line is one word of the call, and no shell reads it again.

So the answer is always one function of the plan, or pass through. Nothing in the command can name a program that is not in the plan.

<a id="the-copying"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/assets/section-spec-the-copying-dark.svg">
  <img src="../docs/assets/section-spec-the-copying-light.svg" alt="The copying" width="100%">
</picture>

Output bytes are equal to the input bytes: same number, same order, same values. An empty input gives an empty output.
