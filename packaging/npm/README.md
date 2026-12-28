Setsuzoku calls the AI tool that a benchmark has proven for a situation, and otherwise changes nothing.

```sh
npm install -g setsuzoku
setsuzoku unit add jq && setsuzoku table use
setsuzoku paste data.json
```

For Linux on x86-64 and arm64. The package holds the programs of the [GitHub release](https://github.com/versatile-sh/setsuzoku/releases) byte for byte, runs nothing while it is installed, and needs no Node.js afterwards.

To take it away: `setsuzoku removal --yes; npm uninstall -g setsuzoku`. The first command takes the hooks out of Claude Code, if you ever ran `setsuzoku setup`. npm cannot do that for you.

[Everything else](https://github.com/versatile-sh/setsuzoku#readme) is in the repository. MIT.
