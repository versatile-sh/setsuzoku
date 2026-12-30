<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/banner-hero-phone-dark.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/banner-hero-phone-light.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-hero-dark.svg">
    <img src="docs/assets/banner-hero-light.svg" alt="Setsuzoku: A tool runs only where it is proven. One program around the tools that promise to save tokens for AI coding agents." width="100%">
  </picture>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#what-is-on-today">What is on today</a> ·
  <a href="docs/DESIGN.md">Design</a> ·
  <a href="https://github.com/versatile-sh/ai-tool-bench">Every result behind each switch</a>
</p>

<a id="install"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-the-first-minute-dark.svg">
  <img src="docs/assets/section-the-first-minute-light.svg" alt="Install" width="100%">
</picture>

For Linux on x86-64 and arm64. Take one line:

| Where | Install | Take it away |
| --- | --- | --- |
| **Claude Code** | `claude plugin marketplace add versatile-sh/setsuzoku && claude plugin install setsuzoku@setsuzoku` | `claude plugin uninstall setsuzoku@setsuzoku` |
| **Homebrew** | `brew install versatile-sh/tap/setsuzoku` | `setsuzoku removal --yes; brew uninstall setsuzoku` |

**Then one command sets it up:**

```sh
setsuzoku start
```

It shows the whole list first, with the size and the address of each tool, and downloads after your yes. `setsuzoku back` takes all of it back. After `setsuzoku start`, with a yes to web pages, 17 ways are on: the set that made whole jobs cost 11% less in [our test](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/overall-usual-start.md).

<details>
<summary><b>What it turns on, and what it asks</b></summary>

- **Four are proven, each by itself:** pasted JSON two ways, and the map of your code for two kinds of question. The map needs Docker.
- **Eleven are on because the whole set was measured together:** short forms for `find`, `ls`, `grep`, `git log`, `git diff` and others. Claude reads them as well as the plain output, and no saving is proven for any of them alone.
- **Two for pasted web pages ask you first,** because a small part is left out.
- **Then it offers what else saves and leaves something out:** pasted JavaScript, pasted logs, and a Claude Code with four built-in tools. Each is a question of its own, and the normal answer is no. The 11% does not include these.
- **A tool that cannot run here is named with the reason,** and the others go on. On arm64 that is most of them.
- **What you switched off or took away stays so.** A second run changes nothing that is right already.
- **Without a terminal nothing is asked.** What leaves something out stays off, and the command for each is printed. `setsuzoku start --yes` does the same in a terminal.
- **It never changes the settings of Claude Code.** The plugin brings its hooks. With another install, `setsuzoku setup` shows that change, and `setsuzoku setup --yes` makes it.

</details>

`start` works from version 0.3.1 on. **We publish nothing on npm:** a package with this name there is not ours.

<details>
<summary><b>What each way does, and the archive by hand</b></summary>

All of them give the same program, byte for byte the one of the [GitHub release](https://github.com/versatile-sh/setsuzoku/releases). None builds anything, and none runs a script while it installs.

- **The plugin brings the hooks,** so `setsuzoku start` is the only command that you need. If you ran it too, only one of the two answers. Inside Claude Code the lines are `/plugin marketplace add versatile-sh/setsuzoku` and `/plugin install setsuzoku@setsuzoku`. Claude Code checks the SHA-256 of the plugin before it unpacks it. The shell of Claude then knows the command `setsuzoku`, and your own terminal does not: for `setsuzoku paste` or the screen, install it with Homebrew too.
- **Homebrew brings the program only.** `setsuzoku setup` adds the hooks when you want them. Take them out with `setsuzoku removal --yes` **before** you uninstall, as in the table, because Homebrew cannot do that for you.
- **Another system gets a clear no.** On a Mac, Homebrew refuses to install, and the plugin says once that it does nothing there. [What a Mac would need](docs/DESIGN.md#decided).
- **On arm64 fewer ways work.** Most tools that we tested, and our own programs in `flavors/`, are x86-64 programs. `setsuzoku unit add` refuses them there. The ways that only call your own programs work, such as `git-short`, and `setsuzoku claude`.
- **Your choices and the ledger stay** in `~/.setsuzoku` after each way of removing. Delete that folder to forget them too.

**The archive by hand.** This downloads the newest release, checks its SHA-256, unpacks it into a folder of its own and runs it once:

```sh
from=https://github.com/versatile-sh/setsuzoku/releases/latest/download
archive=setsuzoku-linux-$(uname -m).tar.gz
curl -fsSL -O $from/$archive -O $from/checksums.txt &&
  sha256sum --check --ignore-missing checksums.txt &&
  mkdir -p setsuzoku && tar -xzf $archive -C setsuzoku &&
  ./setsuzoku/setsuzoku --version
```

Then copy `setsuzoku/setsuzoku` into a folder of your `PATH`. The folder also holds the descriptions of the tools (`units/`), the table (`table.tsv`) and the set for `setsuzoku start` (`start.tsv`). [`install.sh`](install.sh) does the same and puts the files into their places. With [GitHub's command line](https://cli.github.com), `gh attestation verify $archive --repo versatile-sh/setsuzoku` shows that this repository built the file.

To build it yourself you need Docker, and `./build.sh` makes the file `dist/setsuzoku`.

</details>

**One real run,** on 24 December 2026: a tool, the table, then a pasted JSON file gets shorter.

```console
$ setsuzoku unit add units/jq.toml
jq 1.8.1 is installed, and its hash is right. Licence MIT, https://github.com/jqlang/jq
Functions: jq.json-compact, jq.pasted-json
$ setsuzoku table use tables/today.tsv
$ setsuzoku paste data.json > short.json
setsuzoku: JSON, by jq.pasted-json: 37% shorter, 13863 to 8739 bytes. Our tests: nothing of the text is lost.
```

<details>
<summary><b>The whole first minute: a web page, your yes, the clipboard</b></summary>

Long data, code or web pages that you hand to an AI cost money each time it reads them. `paste` makes them shorter first. The lines below come from a real run on 24 December 2026; `data.json` and `page.html` are a list of browser versions and a page of documentation.

**Take the first tools and the table,** from this folder. In the folder of a release the table is `table.tsv`, not `tables/today.tsv`:

```console
$ setsuzoku unit add units/jq.toml
jq 1.8.1 is installed, and its hash is right. Licence MIT, https://github.com/jqlang/jq
Functions: jq.json-compact, jq.pasted-json
$ setsuzoku unit add units/html-to-markdown.toml
html-to-markdown 2.5.3 is installed, and its hash is right. Licence MIT, https://github.com/JohannesKaufmann/html-to-markdown
Functions: html-to-markdown.page, html-to-markdown.pasted-page
$ setsuzoku table use tables/today.tsv
```

The last line also prints what this table turns on, and why.

**JSON** gets shorter without another question, because our tests found nothing missing:

```console
$ setsuzoku paste data.json > short.json
setsuzoku: JSON, by jq.pasted-json: 37% shorter, 13863 to 8739 bytes. Our tests: nothing of the text is lost.
```

**A web page** waits for your yes, because something is missing afterwards. Until then you get it back as it was:

```console
$ setsuzoku paste page.html > page.md
setsuzoku: unchanged: this is HTML, and html-to-markdown.pasted-page waits for your yes. Whole jobs cost 45% less with it, a typical one 42% less, and in our tests 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing. If you want it: setsuzoku accept 'html-to-markdown.pasted-page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
```

**To say yes,** copy the end of that line:

```console
$ setsuzoku accept 'html-to-markdown.pasted-page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
html-to-markdown.pasted-page is on: you accepted that 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing.
It counts from the next `paste` on.
$ setsuzoku paste page.html > page.md
setsuzoku: HTML, by html-to-markdown.pasted-page: 69% shorter, 63245 to 19447 bytes. In our tests of this way 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing.
```

The percent in these lines is the length of your text. A whole job costs less by another number, which stands in the tables above. `setsuzoku accept --not html-to-markdown.pasted-page` takes the yes back.

**Two ways for web pages, and the page decides.** A pasted page with a form field (a list, a text area, or an input that is not hidden, a button or a search by its type) goes only to `page.pasted-page`, our own form, which keeps what the fields hold. Every other page goes to `html-to-markdown.pasted-page` first. When no way that is on fits the page, you get it back as it was. `--by page.pasted-page` or `--by html-to-markdown` takes one way, whatever the page holds. `page.pasted-page` is off until you say yes to what it leaves out: `setsuzoku accept 'page.pasted-page: 13 of 1,134 paragraph starts are missing'`.

- **Markdown** is good for reading text, tables and links. In a test on 27 pages of documentation, work from it cost 40% less than from the HTML, and 131 of 131 answers were right. In that test Claude could fetch the live page again when something was missing.
- **Our form** is good for pages with fields. In the same test it cost 40% less, with 130 of 131 answers right.

Then we asked about saved pages that could not be fetched again ([ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench)):

| Saved pages | From the HTML | From our form | From Markdown |
| --- | ---: | ---: | ---: |
| What fields, choices and links hold, 16 pages | 48 of 48 right | 46 of 48 right, 32% cheaper | 20 of 48 right, 35% cheaper |
| What text and tables hold, 10 pages | 30 of 30 right | 28 of 30 right, 31% cheaper | 29 of 30 right, 35% cheaper |

On form pages Markdown got clearly more answers wrong, so a page with fields never goes to it. Our form was not proven as good as the HTML there, and not worse either: the test is small.

html-to-markdown writes some addresses anew, such as `%2F` for a `/` after the `?`, and a server may read that as another address. `paste` puts each address back as the page wrote it. Where it cannot tell which one that is, you get the page back as it was. The tests of whole jobs ran without this repair. On the 63 pages that show what Markdown leaves out, it changed no count: the 12 lost addresses stand in code blocks, which have no links.

Our form is measured only for pasted pages; it is not offered as a command yet.

The rule looks only at the tags of the page. On those 27 pages of documentation it takes 17 for pages with fields, because of search boxes and menu switches.

**A pasted log** goes to `log.pasted-log`, our own form. **It waits for your yes.** It writes a time only as far as it is new, and gives a name to a start that many lines share. **Both cut texts in the middle,** and Claude has to put them together: 1,417 of 1,998 clock times with a part of a second, 387 of 1,013 `name=value` pairs, 66 of 244 paths and 14 of 129 network addresses. No word and no number is lost, and `paste` uses the form only after the program has made the same log again, byte for byte. In [the test](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/work-pasted-log.md) with 24 logs of 24 server programs, 118 of 120 answers were right with it and 118 without it. Whole jobs cost 11% less. It saves no time: the first words came 14% later. Against [logzip](https://pypi.org/project/logzip/) no lower price is proven; logzip wrote some digits of one log away. The test had logs of 3 to 30 KB, so others stay as they are, and so does every text that is no log for certain: at least 3 of 5 lines need a time near their start.

**From the clipboard:** copy, run `setsuzoku paste --clipboard`, paste. This was tested only with stand-ins for the clipboard, and never with a real one.

</details>

<a id="what-it-is"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-what-it-is-dark.svg">
  <img src="docs/assets/section-what-it-is-light.svg" alt="What it is" width="100%">
</picture>

Many tools promise to save tokens for AI coding agents; some do it only for one command, and some lose what the agent needed. Setsuzoku calls one only where it is **proven** to help, and everything else runs as if nothing were installed.

<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/screen-phone-dark.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/screen-phone-light.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/screen-dark.svg">
    <img src="docs/assets/screen-light.svg" alt="The screen of Setsuzoku in a terminal. Every way stands in a group: on, asks you first, waits for a last proof, or off. The chosen one shows what you run, what runs in its place, how much less there is to read and what is lost. The keys stand at the bottom." width="100%">
  </picture>
</p>

`setsuzoku` opens this screen; here every tool of this repository is added.

<a id="how-it-works"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-how-it-works-dark.svg">
  <img src="docs/assets/section-how-it-works-light.svg" alt="How it works" width="100%">
</picture>

<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/diagram-how-phone-dark.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/diagram-how-phone-light.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/diagram-how-dark.svg">
    <img src="docs/assets/diagram-how-light.svg" alt="How Setsuzoku works, drawn with the two leaves of its mark. Joined: a tool wins. You paste JSON with setsuzoku paste, the tool jq makes it shorter, and whole jobs cost 8% less; a typical one 7% less. Apart: no tool wins. Your agent runs npm test, your own command runs, and your agent reads the same text as always." width="100%">
  </picture>
</p>

<details>
<summary><b>The same in five steps</b></summary>

1. **`setsuzoku start` adds the tools,** or you add single ones. They come unchanged from their makers, checked by hash.
2. **The table says on or off.** It cannot bring in a program.
3. **A tool wins:** the two join, and the tool runs for your command.
4. **No tool wins,** or the tool fails, is too slow or saves no text: your command runs as it always did.
5. **New results make a new table.** `setsuzoku update` tells you what changes, and why.

</details>

<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/diagram-system-phone-dark.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/diagram-system-phone-light.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/diagram-system-dark.svg">
    <img src="docs/assets/diagram-system-light.svg" alt="How Setsuzoku works. A file in units/ describes one tool: its source, hash, licence and call. ai-tool-bench publishes results, and the command table make turns both into one table that says on or off and can never hold a command. Every command of your agent and every text that you hand to setsuzoku paste meets this table. When one way fits and it is on, the original tool runs. When none is on, or the tool fails, is too slow or saves nothing, you get what you would have got without it." width="100%">
  </picture>
</p>

<a id="what-is-on-today"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-what-is-on-today-dark.svg">
  <img src="docs/assets/section-what-is-on-today-light.svg" alt="What is on today" width="100%">
</picture>

<!-- made: on -->
| On today | Runs in its place | Gain |
| --- | --- | --- |
| JSON that you paste | `flavors json` | whole jobs cost **8% less**; a typical job 6% less |
| JSON that you paste | `jq -c .` | whole jobs cost **8% less**; a typical job 7% less |
<!-- /made -->

**The bold number** adds up all examples of the test, as the benchmark does. The typical one counts each example the same.

**`flavors json` has one weakness.** All but one of the answers named the right value, 298 of 299. In 6 of 299 Claude also said something false beside the right value, against 1 of 299 with plain JSON. When `paste` says that nothing of the text is lost, it speaks of the text, not of what Claude answers.

**JSON with a wide table goes to `jq -c .`.** Where `flavors json` would write a table of ten or more columns, jq takes the text, as long as it is on. Old recordings gave a hint, and no proof, that such tables make Claude reason more. A test on new files is under way, and nobody has measured the price of the two ways together. Without jq, `flavors json` takes this text too, and `paste --by flavors` always takes it. Wide JSON that has no spaces already stays as it is, because jq cannot make it shorter.

**A map of your code is on for two questions:** what breaks when a function changes, and how one function reaches another. With [Graphify](docs/GRAPHIFY.md) added, whole jobs cost <!-- made: map -->14%<!-- /made --> less in our test, all of them added up. For "who calls this?" it stays off. It costs a little by itself: in a session where the map can be used, Claude reads our two sentences about it once, at the start, about 61 tokens.

**Pasted web pages and JavaScript wait for your yes,** because the tool leaves something out.

<details>
<summary><b>What each way saves, and what it leaves out</b></summary>

`setsuzoku waiting` shows the line that turns one on.

<!-- made: waiting -->
| Text that you paste | Way | Whole jobs cost | A typical job | What it leaves out or changes |
| --- | --- | ---: | ---: | --- |
| a web page | `html-text.pasted-page` | **49% less** | 46% less | 567 of 568 link addresses, 4 of 48 titles and 37 of 1,002 paragraph starts |
| a web page | `html-to-markdown.pasted-page` | **45% less** | 42% less | 12 of 568 link addresses and 8 of 1,002 paragraph starts |
| a web page | `page.pasted-page` | **41% less** | 40% less | 13 of 1,134 paragraph starts |
| a JavaScript file | `esbuild.pasted-js` | **25% less** | 25% less | 500 of 533 comment starts, 31 of 115 function names, 44 of 1,543 text starts and 6 of 225 member names |
| a log | `log.pasted-log` | **11% less** | 11% less | 1,417 of 1,998 clock times, 387 of 1,013 name=value pairs, 66 of 244 paths and 14 of 129 network addresses are cut in the middle, and Claude puts them together |
<!-- /made -->

</details>

<!-- made: counts -->
**4** on · **7** ask you first · **17** wait for a last proof · **44** left alone
<!-- /made -->

<details>
<summary><b>Every way that we tested, and why it is on or off</b></summary>

<!-- made: short -->
| Today | Why | Which |
| --- | --- | --- |
| **On** | proven | pasted JSON as tables, nothing lost; jq on pasted JSON; Graphify for "how does this reach that?"; Graphify for "what breaks when this changes?" |
| **Asks you first** | it leaves something out, and whole jobs were still cheaper and as good | a web page as plain text; a pasted web page as plain text; html-to-markdown on a pasted web page; a pasted web page without its markup, texts and addresses kept; a pasted log with each time once; esbuild on pasted JavaScript; Claude Code with only Bash, Edit, Read and Write |
| **Waits for a last proof** | proven on the command, and not in whole jobs | jq on a JSON file; `find` with short paths; a short `git log`; a short `git show`; a short `git status`; a short `wc -l` |
|  | Claude reads it as well, and no saving in whole jobs is proven | `git blame` with each commit once; `git diff` with sign and line number once for each block; `git show` with sign and line number once for each block; `git log` with one line above each message; short forms in a line of several commands; `find` with each folder once; `ls` with names beside each other; `git ls-files` with each folder once; `git grep` with each path once; `grep` with each path once; `rg` with each path once |
| **Left alone** | it leaves something out, and whole jobs were still cheaper and as good | flavors-page 1.0.0 to read a web page; flavors-log 1.0.0 to read a log |
|  | proven on the command, and not in whole jobs | yq 4.55.1 to read a JSON file in the test json-in-projects |
|  | it loses something | html-to-markdown on a web page; ast-grep on a Python file; esbuild on a JavaScript file; esbuild on a JavaScript file (only spacing and comments); the sentence "Follow YAGNI principles, and prefer one-liner solutions"; rtk for `find`; rtk for `git diff`; rtk for `git log`; rtk for `git show`; rtk for `ls` |
|  | no saving is proven | yq 4.55.1 to read a JSON file in the test toon-json (42% more to read); Graphify for "who calls this?"; codemod 2.2.1 to make the same change in many places (whole jobs cost 4% more); comby 1.9.0 to make the same change in many places (whole jobs cost 18% more); serena 2.1.0 to find who calls a function (whole jobs cost 18% more); tokensave 7.19.1 to find who calls a function (whole jobs cost 34% more); serena 2.1.0 to ask how a code base hangs together (whole jobs cost 21% more); tokensave 7.19.1 to ask how a code base hangs together (whole jobs cost 26% more); the skill caveman (whole jobs cost 3% more); the skill ponytail (3% off whole jobs can be luck); difftastic for `git diff` in two columns (56% more to read); difftastic for `git diff` in one column (34% more to read); rtk for `diff` (the output is as long); rtk for `grep` (15% less to read can be luck); rtk for `cat` (the output is as long) |
|  | it is not proven to remember better | ai-memory 3.8.1 to remember what an earlier session learned |
|  | it makes whole jobs worse | yek 0.26.0 to read a whole folder |
|  | whole jobs do not exclude a loss | Claude Code without four unused tools, and its own skills listed by name; rtk for `wc -l` |
|  | a simpler way is as good | TOON for a JSON file; TOON for pasted JSON; rtk for `git status` |
|  | its win could be luck | a short `git diff`; `git grep` for `grep -rn`; a short `ls -R` |
|  | not tested | a web page without its markup, texts and addresses kept; the skill megacave; the skill ultracave; `wc -l` without the column; rtk for `git branch`; `git status --short` with each folder once |
<!-- /made -->

In brackets stands what the test measured. `setsuzoku list` says the same for the tools that you have, with the short names that the commands need. [All results, also the bad ones](docs/TABLES.md).

</details>

<details>
<summary><b>What “proven” means, and what these numbers hold for</b></summary>

**Proven:** a text got shorter without a loss, or a whole job with an AI got cheaper, and in tests with whole jobs neither the answers, the price nor the time got worse. We measure that in [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), and a program makes the table from the results.

- The prices come from complete recordings of whole jobs with Claude: one question about one pasted text. A longer talk was not measured, and neither was a job in which Claude changes the text.
- JavaScript was measured with everything that esbuild shortens: no comments, and short names for local variables. TypeScript was not measured, so it stays as it is.

</details>

<details>
<summary><b>More commands, which wait for proof in whole jobs</b></summary>

For these commands a way is proven shorter and loses nothing:

<!-- made: commands -->
| Command | Runs in its place | To read | A typical output | If that program is missing |
| --- | --- | ---: | ---: | --- |
| `find` | `find -printf %P` | **53% less** | 53% less | nothing changes |
| `wc -l` | `wc -l < file` | **28% less** | 66% less | nothing changes |
| `git status` | `git status -sb` | **23% less** | 30% less | nothing changes |
| `git log` | `git log --format` | **16% less** | 18% less | nothing changes |
| `cat FILE.json` | `jq -c . FILE` | **16% less** | 19% less | nothing changes |
| `git show` | `git show -U0 --format` | **15% less** | 22% less | nothing changes |
<!-- /made -->

- **They wait, and are off.** Nobody has proven yet that a whole job with Claude gets cheaper or stays as good. All such ways together take at most <!-- made: most -->1.4%<!-- /made --> off a usual job.
- **You want them now?** `setsuzoku policy commands` turns them on, and `setsuzoku back` takes it back.

**Five more ways, which Claude reads as well:** `lists.find`, `lists.ls`, `changes.diff`, `changes.show` and `blame.lines`. The first four passed [a test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-again-result/README.md) with 34 public projects, and `git blame` passed [an earlier one](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/short-outputs-result/README.md). Claude answered questions about one output. Neither test says anything about the price or the time of a whole job, so all five stay off until you say, for example, `setsuzoku switch lists.find on`.

**Six new ways for the output of commands:** `search` for `grep`, `git grep` and `rg`, `history.log`, `paths.ls-files`, `status.status`, `counts.wc`, and `joined.lines` for a line of several commands. Each output can be made again from its short form byte for byte, and Setsuzoku does that in every call before Claude gets the text. On 26 public projects and one of ours a typical output had 9% to 42% fewer tokens, counted with o200k, which is not the count of Claude ([the exam](flavors/EXAM.md#search-history-paths-and-lines-of-several-commands-2026-12-28)). In [a test](https://github.com/versatile-sh/ai-tool-bench/blob/main/sessions/new-forms-result/README.md) Claude answered as well from `search`, `history.log`, `paths.ls-files` and `joined.lines`; `status.status` and `counts.wc` are not tested. No saving in whole jobs is proven, so all six are off.

**Who gains from this:** people, and agents that write the plain commands. Claude Code mostly does not. In [1,266 recorded sessions](https://github.com/versatile-sh/ai-tool-bench/blob/main/docs/FUNCTIONS.md#how-often-a-wrapper-would-act) it wrote a short form of `git status` by itself, 349 of 349 times. It also joins commands in one line, and there the wrapper does not touch anything unless you turn on `joined.lines`, which is newer than this count. It would have acted in one of these sessions.

Everything else stays untouched. [All results, also the bad ones](docs/TABLES.md), are on a page of their own.

</details>

<a id="what-you-can-rely-on"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-what-you-can-rely-on-dark.svg">
  <img src="docs/assets/section-what-you-can-rely-on-light.svg" alt="What you can rely on" width="100%">
</picture>

- **Nothing chosen, nothing changed:** your command runs as it is.
- **A tool that fails was never there:** you get the original output.
- **A table cannot bring in a program.**
- **The tools stay the originals:** we change nothing in them.
- **It is no sandbox:** tools run with your rights. [More](SECURITY.md).

<details>
<summary><b>The same five, with every condition</b></summary>

- **Nothing chosen, nothing changed.** The program becomes your command: same output, same errors, same order, same exit code, same signals.
- **A tool that fails was never there.** If it crashes, takes too long, gives a wrong exit code or a text that is not shorter, the original output stays.
- **A table cannot bring in a program.** It can only say on or off for tools that you installed, in the version that was measured.
- **Tools stay the originals.** We copy no code and change nothing in them. Each has its own licence; the list is in the [design](docs/DESIGN.md#licences).
- **It is no sandbox.** Tools run with your rights, and we do not check their code. [SECURITY.md](SECURITY.md) says more, and where to report a hole.

Linux is the only system that it runs on. We work on x86-64; on arm64 the same tests run before each release.

</details>

<details>
<summary><b>Use it with Claude Code, and see what it does</b></summary>

<a id="use-it"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-use-it-dark.svg">
  <img src="docs/assets/section-use-it-light.svg" alt="Use it" width="100%">
</picture>

**With Claude Code:**

```sh
setsuzoku setup          # shows the change of your settings, writes nothing
setsuzoku setup --yes    # makes it
setsuzoku removal --yes  # takes it back, byte for byte
```

Your command always runs first, unchanged, under your own rules. If a tool is proven for it, Claude then reads the shorter text of the tool. So no new question about permission comes up. Commands with a pipe, a variable or a star, and several commands in one line, are left alone, unless you turn on `joined.lines`. Today no tool is on for a command by itself, so this counts for the ways that you turn on. A running session keeps its choices; a change counts from the next one.

**Start Claude Code without tools that you do not need:** Claude Code sends the description of each built-in tool with every session. `setsuzoku claude` starts it with your words as they are, and can shorten this in two ways. We tried both in 41 jobs, 142 sessions for each way and 142 without one. A skill or a setting of your own stays as it is, and until you choose a way the command is plain `claude`. A tool that you name on the command line always stays. If you like it: `alias claude='setsuzoku claude'`.

- **Only Bash, Edit, Read and Write: your choice.** Whole jobs cost 29% less in total, and 134 of 142 were right against 131. Right after another session, when Claude Code finds a part of its start in the cache, it is 13% less. You give up helpers, skills, web pages and the search for more tools, and the tools of MCP servers are all described at the start. These jobs cannot show what you would miss. `setsuzoku waiting` shows the line that turns it on.
- **Without four unused tools, and the built-in skills listed by name: off.** Whole jobs cost 22% less in total, and 130 of 142 were right against 131. That can be chance, but for a way of our own one right job fewer is enough to leave it off.

**See what it does:**

| Command | What it shows |
| --- | --- |
| `setsuzoku` | a screen with every way, on or off: switch it there, sorted by state or by what you do, with its proof |
| `setsuzoku list` | every function, on or off, with the reason from the benchmark |
| `setsuzoku explain -- cat data.json` | what would happen with this command |
| `setsuzoku waiting` | the ways that wait for your yes: the saving, the loss, the proof |
| `setsuzoku tested` | the results about tools that are not installed here |
| `setsuzoku sentences` | sentences for your own instructions that are proven to help; today there is none. You put them there yourself, never the program |

**What it did for you:** `setsuzoku gain` says it in a few lines, and `setsuzoku gain --json` says it to a program:

```console
$ setsuzoku gain
Today     1 of 2 calls got shorter: 12,000 to 8,000 bytes, 33% less, about 1,000 tokens less
All time  3 of 7 calls got shorter: 36,000 to 19,000 bytes, 47% less, about 4,250 tokens less
Best      jq.pasted-json, 16,000 bytes less in all
No help   lists.find, the original was given in 4 of 5 calls
Left out  1 of 8 calls, because the size of the original is not known
Tokens are an estimate, 4 bytes to a token. More: setsuzoku page
```

These numbers are invented, from a test. No line speaks of money, because only tests of whole jobs measure that. `setsuzoku page` opens one page with every way. Both read a small ledger in `~/.setsuzoku`, which holds only times, sizes and names of ways, never a text, a path or a command line, and is never sent anywhere. `setsuzoku ledger off` stops it and `setsuzoku ledger clear` empties it.

**What the ledger takes on disk:** about 46 bytes for each call that a way handled, so 1,000 calls are 46 KB. At 1 MiB, after about 22,800 calls, older calls are added up by day, and the file is small again: 27 KB in our measurement. The page beside it takes about 9 KB.

**In the status line of Claude Code,** if you want it. It is off, and Setsuzoku never writes this setting, because Claude Code has room for only one status line and it may be yours. Without one, add this to `~/.claude/settings.json`:

```json
"statusLine": { "type": "command", "command": "setsuzoku gain --line" }
```

With a script of your own, add the line `setsuzoku gain --line` at its end. It prints, for example, `setsuzoku: 33% less to read in 2 calls today`, and nothing on a day without a call. It needs `setsuzoku` in your own `PATH`.

**Sentences at the end of a request.** After your yes, a request that ends with `+NAME` also tells Claude one sentence. All are off until then. `+holes` asks it to repair the security holes that are already there, `+defects` to name only real defects with an input and a wrong result, and `+decided` to note what you decided for the next session. **`+holes` is tested in whole jobs:** Claude repaired a small service 60 times with it and 60 times without it. 59 services had nothing left to repair with it and 3 without it, a job cost 72% more and took more than twice the time. Without it, Claude often named the holes and asked whether to repair them. The page of that test is still being written. **Nobody has tested `+defects` and `+decided` in whole jobs**, so their price and their use are not known. `+attacker` costs 73.5% more for a typical job. To switch one on: `setsuzoku accept 'holes: a job costs 72% more'`, and `setsuzoku accept --not holes` takes it back.

**The price of a skill, when it starts.** `setsuzoku accept 'skill-prices: it tells you what four skills cost in our test, and Claude reads nothing of it'` turns it on. It is off until then. When `blast-radius`, `unslop`, `code-review-and-quality` or `security-and-hardening` starts, you read what our test found. The skill starts as before, and Claude is told nothing.

**When there are new results:** `setsuzoku update PATH/ai-tool-bench/results --look` shows what would change, and why. Without `--look` it changes it, from the next session on. A tool that is proven goes on. A tool that lost its proof goes off.

</details>

<details>
<summary><b>You have the last word: accept, switch, undo</b></summary>

<a id="you-have-the-last-word"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-you-have-the-last-word-dark.svg">
  <img src="docs/assets/section-you-have-the-last-word-light.svg" alt="You have the last word" width="100%">
</picture>

| Command | What it does |
| --- | --- |
| `setsuzoku accept 'FUNCTION: LOSS'` | turns on a way that leaves something out. You repeat what it loses, word for word. When new results change the loss, your old yes ends and the program asks again |
| `setsuzoku policy commands` | turns on every way that is proven shorter on its command and loses nothing. Of two ways for one command, the shorter one runs if its program is there |
| `setsuzoku policy proven` | the normal state: only a way that was also tested in whole jobs, without harm, is on |
| `setsuzoku switch FUNCTION on\|off\|auto` | overrules the table for one function |
| `setsuzoku back` | undoes the last change |
| `setsuzoku off` | stops everything at once |

**A saving holds for the jobs that were recorded:** questions about one text that a person pasted. A name with `pasted` in it is a way for `paste`, and only there. When Claude itself reads the file with `cat`, nobody has measured the price yet.

</details>

<details>
<summary><b>Add a tool, in one text file</b></summary>

<a id="add-a-tool"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-add-a-tool-dark.svg">
  <img src="docs/assets/section-add-a-tool-light.svg" alt="Add a tool" width="100%">
</picture>

A tool is one text file in `units/`. It says where the tool comes from, its SHA-256, its licence, and for each function the command, the flags and the call. [`units/jq.toml`](units/jq.toml) is a short example. The line `title` is the name for people. The line `category` says what the person is doing, such as `Web page` or `Command output`, and `setsuzoku list` is sorted by it. The line `measured` names the test in the benchmark, and without a test the tool stays off. A function for the start of a session can name a file with its words, `text = "FILE"`, in place of a call. A function that reads a text can name a call that makes the original again, `back = [...]`; Setsuzoku runs it each time, and when one byte differs you get the original. For JSON, `same = "json"` lets the spacing differ and nothing else. A way for a pasted web page that keeps what form fields hold says `form_fields = true`; a page with fields goes to such a way only. A way for pasted JSON can name another way for wide tables, `wide_tables = { most_columns = 9, by = "jq.pasted-json" }`.

<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/diagram-structure-phone-dark.svg">
    <source media="(max-width: 600px)" srcset="docs/assets/diagram-structure-phone-light.svg">
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/diagram-structure-dark.svg">
    <img src="docs/assets/diagram-structure-light.svg" alt="Where things live. You write one file in units, for example units/jq.toml: where the tool comes from, its hash, its licence and its call. The benchmark writes best.json, which says what won. The program makes a table in tables from both, on or off for each thing that a tool does. src/plan.rs reads it and chooses, and src/run.rs starts the tool or your own command. The tests in spec and tests hold for any program that does the same." width="100%">
  </picture>
</p>

Nobody writes a table by hand. New results make the table, the tables of these pages and the pictures again, with one command:

```sh
./tables/renew.sh PATH/ai-tool-bench/results
```

</details>

<details>
<summary><b>Development and tests</b></summary>

<a id="development-and-tests"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-development-and-tests-dark.svg">
  <img src="docs/assets/section-development-and-tests-light.svg" alt="Development and tests" width="100%">
</picture>

| Command | What it does |
| --- | --- |
| `mise run check` | lint, all tests and Semgrep, before every push |
| `./build.sh` | builds `dist/setsuzoku` and the archives for x86-64 and arm64, in a container |
| `mise run packages` | builds the files of a release, packs them for npm, Claude Code and Homebrew, and tries them in clean containers |
| `bench/plugin.sh CLAUDE FAKEMODEL` | the plugin in the real Claude Code, from `marketplace add` to `uninstall`, without a way out to the internet |
| `./demo/run.sh` | shows two **invented** tables and two invented tools in an empty folder: one goes off, another goes on, without a new build |
| `bench/claude.sh CLAUDE FAKEMODEL` | the real Claude Code in a container without network, with a scripted model |
| `bench/all-tools.sh CLAUDE FAKEMODEL FOLDER` | the same with every tool installed: only what is on may change an output |
| `bench/weight.sh STORE INPUTS` | time and memory of the wrapper and of each tool; refuses while the computer is busy |

**You install one program, and it is written in Rust.** Rattle is a language in which a program can carry a proof that a computer checks. We want to write the small part that decides a second time in Rattle, to check the first one. That version is not written yet, and it will be a check for us, not a second thing to install. [The rules that both have to follow](spec/README.md) are written down, with tests for any program.

Why it is built this way, what is not proven, and what comes later: [docs/DESIGN.md](docs/DESIGN.md).

</details>

<details>
<summary><b>Report a problem, or send a change</b></summary>

<a id="contributing"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-contributing-dark.svg">
  <img src="docs/assets/section-contributing-light.svg" alt="Contributing" width="100%">
</picture>

A command that came back different, or a tool that is missing: [open an issue](https://github.com/versatile-sh/setsuzoku/issues/new/choose). [CONTRIBUTING.md](CONTRIBUTING.md) says how a change gets in, and the [code of conduct](CODE_OF_CONDUCT.md) counts for everybody.

</details>

<a id="license"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-license-dark.svg">
  <img src="docs/assets/section-license-light.svg" alt="License" width="100%">
</picture>

[MIT](LICENSE).
