# Security policy

Report a vulnerability privately through [versatile.sh/contact](https://versatile.sh/contact). Do not open a public issue for it.

Say which version or commit you use, how to repeat the problem, and what somebody could do with it. We confirm that we got it, and we tell you about the repair or the decision before anything becomes public.

Only the newest version gets repairs.

## What Setsuzoku does on your computer

- It runs the command that you or your agent wrote, with your rights. It is no sandbox, and it makes no command safer.
- It calls only tools that you installed with `setsuzoku unit add`. A download has to match the SHA-256 in its description. A file that changed later is not called until you say `setsuzoku renew`.
- A table cannot bring in a program. It only says on or off for tools that you have.
- A tool sees the text that it makes shorter. The tools are the work of other people, and we do not check their code. Read a description from a stranger before you add it.
- It uses the network only for `setsuzoku unit add`, and it sends nothing about you.
- `setsuzoku setup` shows the change of your Claude Code settings first and writes only with `--yes`. `setsuzoku removal --yes` takes it back.
