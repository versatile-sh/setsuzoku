---
title: "Write a unit"
seoTitle: "Add a tool of your own: write a unit · Setsuzoku"
description: "A unit is one text file that describes a tool: where it comes from, its SHA-256, its licence and the call for each of its functions."
updated: "2026-12-29"
---

A tool is one text file in `units/`. It says where the tool comes from, its SHA-256, its licence, and for each function the command, the flags and the call. [`units/jq.toml`](https://github.com/versatile-sh/setsuzoku/blob/main/units/jq.toml) is a short example. The line `title` is the name for people. The line `category` says what the person is doing, such as `Web page` or `Command output`, and `setsuzoku list` is sorted by it. The line `measured` names the test in the benchmark, and without a test the tool stays off. A function for the start of a session can name a file with its words, `text = "FILE"`, in place of a call. A function that reads a text can name a call that makes the original again, `back = [...]`; Setsuzoku runs it each time, and when one byte differs you get the original. For JSON, `same = "json"` lets the spacing differ and nothing else. A way for a pasted web page that keeps what form fields hold says `form_fields = true`; a page with fields goes to such a way only. A way for pasted JSON can name another way for wide tables, `wide_tables = { most_columns = 9, by = "jq.pasted-json" }`.

## A short example: units/jq.toml

```toml
unit = "jq"
version = "1.8.1"
licence = "MIT"
home = "https://github.com/jqlang/jq"
processor = "x86_64"
bytes = 2255816
files = ["jq"]

[source]
kind = "file"
url = "https://github.com/jqlang/jq/releases/download/jq-1.8.1/jq-linux-amd64"
hash = "020468de7539ce70ef1bceaf7cde2e8c4f2ca6c3afb84642aabc5c97d9fc2a0d"

[[function]]
name = "json-compact"
title = 'jq on a JSON file'
what = "a JSON file without the spacing"
category = "Data"
way = "filter"
command = ["cat"]
endings = [".json"]
output = { kind = "json", least = 1500, most = 30000 }
call = ["{unit}/jq", "-c", ".", "{file}"]
measured = { test = "toon-json", side = "jq-compact" }

[[function]]
name = "pasted-json"
title = 'jq on pasted JSON'
what = "JSON that you hand over, without the spacing"
category = "Data"
way = "paste"
output = { kind = "json", least = 3000, most = 68000 }
call = ["{unit}/jq", "-c", "."]
measured = { test = "work-toon", side = "compact-json" }
```

## Add it

```sh
setsuzoku unit add units/jq.toml
```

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

Our program uses only libraries with free licences (MIT, Apache-2.0, Zlib and the like). `build.sh` builds it with musl, which is MIT. A static build with glibc would put LGPL code into our file, so do not ship one. It also collects the licence texts of these libraries in `dist/LIBRARIES.txt`, and the archive that people download holds that file.
