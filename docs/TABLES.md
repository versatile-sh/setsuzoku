<a id="all-results"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-tables-all-results-dark.svg">
  <img src="assets/section-tables-all-results-light.svg" alt="All results" width="100%">
</picture>

The [README](../README.md#what-is-on-today) shows what is on, what waits for your yes and what waits for proof in whole jobs. This page shows the rest. The program makes all these tables from the results of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), and a test compares them with both pages.

<a id="what-stays-untouched-and-why"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-tables-what-stays-untouched-and-why-dark.svg">
  <img src="assets/section-tables-what-stays-untouched-and-why-light.svg" alt="What stays untouched, and why" width="100%">
</picture>

The names are those of `setsuzoku list`.

<!-- made: untouched -->
| What stays untouched | Why |
| --- | --- |
| `ast-grep.outline`, `esbuild.js-minify`, `esbuild.js-whitespace`, `rtk.find`, `rtk.git-diff`, `rtk.git-log`, `rtk.git-show`, `rtk.ls` | it loses information |
| `caveman.caveman`, `difftastic.git-diff`, `difftastic.git-diff-inline`, `graphify.who-calls`, `ponytail.rules`, `rtk.diff`, `rtk.grep`, `rtk.read` | it saves nothing that is proven |
| `rtk.git-status`, `toon.json`, `toon.pasted-json` | a plain way does as well |
| `git-short.diff` | its win could be luck |
| `esbuild.pasted-js`, `html-text.page`, `html-text.pasted-page`, `html-to-markdown.page`, `html-to-markdown.pasted-page` | it leaves something out, and whole jobs were still cheaper and as good: it waits for your yes |
| `graphify.how-reaches`, `graphify.what-breaks` | it won in whole jobs, and our way of calling it is not tested yet |
| `caveman.megacave`, `caveman.ultracave`, `rtk.git-branch` | no test has measured it |
| `wc-short.lines` | another way is on for the same command |
<!-- /made -->

Every other call stays as it is, too. The program becomes your command, with the same output, errors and exit code.

<a id="tested-but-this-program-cannot-call-it"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/section-tables-tested-but-this-program-cannot-call-it-dark.svg">
  <img src="assets/section-tables-tested-but-this-program-cannot-call-it-light.svg" alt="Tested, but this program cannot call it" width="100%">
</picture>

<!-- made: tested -->
| Tested, but this program cannot call it | For what | Result |
| --- | --- | --- |
| codemod 2.2.1 | make the same change in many places | it saves nothing that is proven |
| comby 1.9.0 | make the same change in many places | it saves nothing that is proven |
| yq 4.55.1 | read a JSON file | it saves nothing that is proven |
| yek 0.26.0 | read a whole folder | it loses information |
<!-- /made -->
