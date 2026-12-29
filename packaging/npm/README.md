Setsuzoku calls the AI tool that a benchmark has proven for a situation, and otherwise changes nothing.

```sh
npm install -g setsuzoku
setsuzoku start
```

`setsuzoku start` shows the tools that we recommend, asks, and downloads them by their hash. `setsuzoku back` takes all of it back.

For Linux on x86-64 and arm64. The package holds the programs of the [GitHub release](https://github.com/versatile-sh/setsuzoku/releases) byte for byte, runs nothing while it is installed, and needs no Node.js afterwards.

To take it away: `setsuzoku removal --yes; npm uninstall -g setsuzoku`. The first command takes the hooks out of Claude Code, if you ever ran `setsuzoku setup`. npm cannot do that for you.

[Everything else](https://github.com/versatile-sh/setsuzoku#readme) is in the repository. MIT.
