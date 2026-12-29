<a id="security-policy"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-security-security-policy-dark.svg">
  <img src="docs/assets/section-security-security-policy-light.svg" alt="Security policy" width="100%">
</picture>

Report a vulnerability privately through [versatile.sh/contact](https://versatile.sh/contact). Do not open a public issue for it.

Say which version or commit you use, how to repeat the problem, and what somebody could do with it. We confirm that we got it, and we tell you about the repair or the decision before anything becomes public.

Only the newest version gets repairs.

<a id="what-setsuzoku-does-on-your-computer"></a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/section-security-what-setsuzoku-does-on-your-computer-dark.svg">
  <img src="docs/assets/section-security-what-setsuzoku-does-on-your-computer-light.svg" alt="What Setsuzoku does on your computer" width="100%">
</picture>

- It runs the command that you or your agent wrote, with your rights. It is no sandbox, and it makes no command safer.
- It calls only tools that you installed with `setsuzoku start` or `setsuzoku unit add`. A download has to match the SHA-256 in its description. A file that changed later is not called until you say `setsuzoku renew`.
- A table cannot bring in a program. It only says on or off for tools that you have.
- A tool sees the text that it makes shorter. The tools are the work of other people, and we do not check their code. Read a description from a stranger before you add it.
- It uses the network only for `setsuzoku start` and `setsuzoku unit add`, when you run them, and it sends nothing about you. `start` lists every tool with its address before the first download, and in a terminal it waits for your yes. Without a terminal, or with `--yes`, running it is the yes. For Graphify, Docker also fetches an image that is named by its hash. No hook and no session downloads anything.
- We publish nothing on npm: a package with our name there is not ours. The plugin and the Homebrew formula hold or name the files of the GitHub release, with their SHA-256. None runs a script while it installs. The plugin starts its hooks from the next session on, without a question of ours, because installing it is your yes.
- `setsuzoku start` does not touch the settings of Claude Code. `setsuzoku setup` shows the change of your Claude Code settings first and writes only with `--yes`. `setsuzoku removal --yes` takes it back.
