# All results

The [README](../README.md#what-is-on-today) shows what is on, what waits for your yes and what waits for proof in whole jobs. This page shows the rest. The program makes all these tables from the results of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), and a test compares them with both pages.

## What stays untouched, and why

The names are those of `renketsu list`.

<!-- made: untouched -->
| What stays untouched | Why |
| --- | --- |
| `ast-grep.outline`, `esbuild.js-minify`, `esbuild.js-whitespace`, `rtk.find`, `rtk.git-diff`, `rtk.git-log`, `rtk.git-show`, `rtk.ls` | it loses information |
| `caveman.caveman`, `difftastic.git-diff`, `difftastic.git-diff-inline`, `ponytail.rules`, `rtk.diff`, `rtk.grep`, `rtk.read` | it saves nothing that is proven |
| `rtk.git-status`, `toon.json`, `toon.pasted-json` | a plain way does as well |
| `git-short.diff` | its win could be luck |
| `esbuild.pasted-js`, `html-text.page`, `html-text.pasted-page`, `html-to-markdown.page`, `html-to-markdown.pasted-page` | it leaves something out, and whole jobs were still cheaper and as good: it waits for your yes |
| `caveman.megacave`, `caveman.ultracave`, `rtk.git-branch` | no test has measured it |
| `wc-short.lines` | another way is on for the same command |
<!-- /made -->

Every other call stays as it is, too. The program becomes your command, with the same output, errors and exit code.

## Tested, but this program cannot call it

<!-- made: tested -->
| Tested, but this program cannot call it | For what | Result |
| --- | --- | --- |
| codemod 2.2.1 | make the same change in many places | its test with whole jobs is not complete yet |
| comby 1.9.0 | make the same change in many places | it saves nothing that is proven |
| graphify 0.9.133 | ask how a code base hangs together | its test with whole jobs is not complete yet |
| yq 4.55.1 | read a JSON file | it saves nothing that is proven |
| yek 0.26.0 | read a whole folder | it loses information |
<!-- /made -->
