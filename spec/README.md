# The two small parts, exactly

This page describes the two parts that carry the promise of the project: the **decision** and the **copying of bytes**. Any program that follows this page can be tested with the same files. The tests are in `tests/shared.rs`. Set `AI_TOOL_SELECT_PROGRAM` to test another program.

## Commands under test

| Command | What it does |
| --- | --- |
| `PROGRAM decide PLAN -- WORD...` | prints the name of the chosen function, or `pass through`, and a new line |
| `PROGRAM copy` | writes everything from standard input to standard output |

Both end with exit code 0.

## The plan

A plan is a text file. Fields are separated by one tab. Lines end with one new line, the last line too.

```
ai-tool-select-plan	1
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
end	<number of functions>
```

The lines from `function` to `call` come once for each function. After the line `function`, the others may come in any order.

- `way` is `instead`, `filter` or `session`.
- `command`, `flags`, `endings`, `output`, `exits` and `call` come at most once for a function. `file` and `env` may repeat.
- A word is never empty. A number has 1 to 19 digits and nothing else. An exit code is 0 to 255.
- A path starts with `/`. The name of a variable is not empty and holds no `=`.
- `instead` needs `command` and `exits`, and has no `output`. `filter` needs `command` and `output`. `session` has no `command`. Each needs `call` and at least one `file`.
- A plan holds at most 256 functions.

**Any other text is a broken plan, and a broken plan chooses nothing.** There is no error message, no guess and no use of the part that could be read.

## The decision

The input is a plan and the words of one command. A function fits when all of this holds:

1. The command starts with the words of `command`.
2. Each later word that starts with `-` is one of `flags`.
3. If there are `endings`, or if one word of `call` is `{file}`, exactly one later word does not start with `-`.
4. If there are `endings`, that word ends with one of them.

If exactly one function fits, it is chosen. If none or more than one fits, the command passes through.

So the answer is always one function of the plan, or pass through. Nothing in the command can name a program that is not in the plan.

## The copying

Output bytes are equal to the input bytes: same number, same order, same values. An empty input gives an empty output.
