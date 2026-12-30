---
title: "Paste shorter text"
seoTitle: "Make pasted JSON, logs and web pages shorter · Setsuzoku"
description: "setsuzoku paste makes a long JSON file, web page, log or script shorter before you hand it to an AI, and says when something is left out."
updated: "2026-12-29"
---

Long data, code or web pages that you hand to an AI cost money each time it reads them. `paste` makes them shorter first.

## Take the first tools and the table

From a folder of the repository. In the folder of a release the table is `table.tsv`, not `tables/today.tsv`.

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

## JSON

**JSON** gets shorter without another question, because our tests found nothing missing:

```console
$ setsuzoku paste data.json > short.json
setsuzoku: JSON, by jq.pasted-json: 37% shorter, 13863 to 8739 bytes. Our tests: nothing of the text is lost.
```

## A web page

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

The percent in these lines is the length of your text. A whole job costs less by another number, which is measured on [the bench](https://bench.versatile.sh). `setsuzoku accept --not html-to-markdown.pasted-page` takes the yes back.

## Two ways for web pages

**Two ways for web pages, and the page decides.** A pasted page with a form field (a list, a text area, or an input that is not hidden, a button or a search by its type) goes only to `page.pasted-page`, our own form, which keeps what the fields hold. Every other page goes to `html-to-markdown.pasted-page` first. When no way that is on fits the page, you get it back as it was. `--by page.pasted-page` or `--by html-to-markdown` takes one way, whatever the page holds. `page.pasted-page` is off until you say yes to what it leaves out: `setsuzoku accept 'page.pasted-page: 13 of 1,134 paragraph starts are missing'`.

- **Markdown** is good for reading text, tables and links. In a test on 27 pages of documentation, work from it cost 40% less than from the HTML, and 131 of 131 answers were right. In that test Claude could fetch the live page again when something was missing.
- **Our form** is good for pages with fields. In the same test it cost 40% less, with 130 of 131 answers right.

We also asked about saved pages that could not be fetched again. On form pages Markdown got clearly more answers wrong, so a page with fields never goes to it. Our form was not proven as good as the HTML there, and not worse either: the test is small. The numbers are in [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench).

html-to-markdown writes some addresses anew, such as `%2F` for a `/` after the `?`, and a server may read that as another address. `paste` puts each address back as the page wrote it. Where it cannot tell which one that is, you get the page back as it was. The tests of whole jobs ran without this repair. On the 63 pages that show what Markdown leaves out, it changed no count: the 12 lost addresses stand in code blocks, which have no links.

Our form is measured only for pasted pages; it is not offered as a command yet.

The rule looks only at the tags of the page. On those 27 pages of documentation it takes 17 for pages with fields, because of search boxes and menu switches.

## A log

**A pasted log** goes to `log.pasted-log`, our own form. **It waits for your yes.** It writes a time only as far as it is new, and gives a name to a start that many lines share. **Both cut texts in the middle,** and Claude has to put them together: 1,417 of 1,998 clock times with a part of a second, 387 of 1,013 `name=value` pairs, 66 of 244 paths and 14 of 129 network addresses. No word and no number is lost, and `paste` uses the form only after the program has made the same log again, byte for byte. In [the test](https://github.com/versatile-sh/ai-tool-bench/blob/main/results/work-pasted-log.md) with 24 logs of 24 server programs, 118 of 120 answers were right with it and 118 without it. Whole jobs cost 11% less. It saves no time: the first words came 14% later. Against [logzip](https://pypi.org/project/logzip/) no lower price is proven; logzip wrote some digits of one log away. The test had logs of 3 to 30 KB, so others stay as they are, and so does every text that is no log for certain: at least 3 of 5 lines need a time near their start.

## From the clipboard

**From the clipboard:** copy, run `setsuzoku paste --clipboard`, paste. This was tested only with stand-ins for the clipboard, and never with a real one.
