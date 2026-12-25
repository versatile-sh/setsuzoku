# The exam of 2026-12-24

Before a recording with Claude, a flavour must pass one test without a model. In the cases `html-to-markdown` and `toon-json` of [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench), every fact that the plain page or the plain JSON has must still be there, and the tokens must be at most those of the best tool. The plan was written before the run. One run of each case.

Two forms took part. They differ in pages only. Form A writes a common beginning of any link address once. Form B does so only for addresses without a host.

| Input | Side | Facts still there | Tokens (o200k) | Tokens (cl100k) |
|---|---|---|---|---|
| 63 documentation pages | plain HTML | 1,705 of 1,705 | 495,775 | 493,380 |
| | html-to-markdown 2.5.3 | 1,685 of 1,705 | 140,176 | 140,483 |
| | form A | 1,277 of 1,705 | 111,713 | 111,494 |
| | form B | 1,692 of 1,705 | 114,530 | 114,545 |
| 17 JSON files | plain JSON | 2,912 of 2,912 | 65,291 | 64,942 |
| | TOON 4.4.0 | 2,912 of 2,912 | 54,473 | 54,509 |
| | forms A and B, same output | 2,912 of 2,912 | 39,235 | 38,900 |

**Pages failed.** Both forms lose facts: form A 415 link addresses and 13 paragraph starts, form B 13 paragraph starts. The rule is that nothing may be missing, so it fails also where the other tool loses more and is longer. In 5 cases that were traced for form B, the page has two spaces and the short text has one. The other missing facts were not traced. No page code is in this package. These pages are practice from now on: a later try needs a new exam on pages that nobody has looked at.

**JSON passed**, and goes on as form A, to a recording with whole jobs.

One thing changed after the plan was written and before there was any number: a print for debugging was removed from both forms.

The programs of that run had both `page` and `json`. The program of this package has `json` only. It printed the same bytes as form A for the 17 files of the exam and for the 19 files of `corpus/corpus.tsv`.
