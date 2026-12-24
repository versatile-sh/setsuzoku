<a id="contributing"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-contributing-page-contributing-dark.svg">
  <img src="docs/assets/section-contributing-page-contributing-light.svg" alt="Contributing" width="100%">
</picture>

A command that came back different, a tool that is missing, or a text that got shorter than it should: [open an issue](https://github.com/versatile-sh/setsuzoku/issues/new/choose), and the form asks for what we need. Everybody here follows the [code of conduct](CODE_OF_CONDUCT.md).

<a id="what-belongs-here-and-what-does-not"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-contributing-page-what-belongs-here-and-what-does-not-dark.svg">
  <img src="docs/assets/section-contributing-page-what-belongs-here-and-what-does-not-light.svg" alt="What belongs here, and what does not" width="100%">
</picture>

- **Which tool wins is not decided here.** The tables come from [ai-tool-bench](https://github.com/versatile-sh/ai-tool-bench). Do not change a table by hand. If you think that a verdict is wrong, open an issue there.
- **A new tool is one file** in `units/`. Copy [`units/jq.toml`](units/jq.toml). It names the download, its SHA-256, the licence and the test in the benchmark.
- **When in doubt, the original output stays.** A change that weakens this will not be taken.

<a id="requirements"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-contributing-page-requirements-dark.svg">
  <img src="docs/assets/section-contributing-page-requirements-light.svg" alt="Requirements" width="100%">
</picture>

[mise](https://mise.jdx.dev) installs the pinned Rust and Node.js. Semgrep runs from `PATH`. Docker is needed for `build.sh` and for the scripts in `bench/`.

```sh
mise install
lefthook install
```

<a id="before-a-pull-request"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-contributing-page-before-a-pull-request-dark.svg">
  <img src="docs/assets/section-contributing-page-before-a-pull-request-light.svg" alt="Before a pull request" width="100%">
</picture>

1. `mise run check` passes. It runs rustfmt, clippy, all tests, the lint of the README and Semgrep on new findings. lefthook runs it before every push.
2. A repair comes with a test that fails without it.
3. A change of the decision or of the copying of bytes changes [spec/README.md](spec/README.md) and its test files, too.

One concern per commit, and each commit builds. Open the pull request against `main` from a branch of its own.

By sending a change you agree that it is published under the [MIT licence](LICENSE). Send only code that you may give away like this.
