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
| `claude-short.four-tools`, `esbuild.pasted-js`, `html-text.page`, `html-text.pasted-page`, `html-to-markdown.pasted-page`, `log.pasted-log`, `page.pasted-page` | it leaves something out, and whole jobs were still cheaper and as good |
| `blame.lines`, `changes.diff`, `changes.show`, `history.log`, `joined.lines`, `lists.find`, `lists.ls`, `paths.ls-files`, `search.git-grep`, `search.grep`, `search.rg` | Claude reads it as well, and no saving in whole jobs is proven |
| `ast-grep.outline`, `esbuild.js-minify`, `esbuild.js-whitespace`, `html-to-markdown.page`, `rtk.find`, `rtk.git-diff`, `rtk.git-log`, `rtk.git-show`, `rtk.ls` | it loses something |
| `caveman.caveman`, `difftastic.git-diff`, `difftastic.git-diff-inline`, `graphify.who-calls`, `ponytail.rules`, `rtk.diff`, `rtk.grep`, `rtk.read` | no saving is proven |
| `claude-short.gentle`, `rtk.wc` | whole jobs do not exclude a loss |
| `rtk.git-status`, `toon.json`, `toon.pasted-json` | a simpler way is as good |
| `git-short.diff`, `grep-short.tree`, `ls-short.tree` | its win could be luck |
| `caveman.megacave`, `caveman.ultracave`, `counts.wc`, `page.page`, `rtk.git-branch`, `status.status` | not tested |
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
| codemod 2.2.1 | make the same change in many places | no saving is proven |
| comby 1.9.0 | make the same change in many places | no saving is proven |
| flavors-log 1.0.0 | read a log | it leaves something out, and whole jobs were still cheaper and as good |
| flavors-page 1.0.0 | read a web page | it leaves something out, and whole jobs were still cheaper and as good |
| serena 2.1.0 | find who calls a function | no saving is proven |
| tokensave 7.19.1 | find who calls a function | no saving is proven |
| serena 2.1.0 | ask how a code base hangs together | no saving is proven |
| tokensave 7.19.1 | ask how a code base hangs together | no saving is proven |
| yq 4.55.1 | read a JSON file in the test json-in-projects | proven on the command, and not in whole jobs |
| ai-memory 3.8.1 | remember what an earlier session learned | it is not proven to remember better |
| yq 4.55.1 | read a JSON file in the test toon-json | no saving is proven |
| yek 0.26.0 | read a whole folder | it makes whole jobs worse |
<!-- /made -->
