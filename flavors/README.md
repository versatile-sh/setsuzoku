# flavors

A filter that makes JSON shorter before a model reads it, and loses nothing. It reads the standard input and writes the standard output. No files, no network, no settings.

`flavors json` writes lists of similar objects as tables, and `flavors json --back` makes JSON again:

```
{"users": [{"id": 1, "name": "Ada", "v": 1.0}, {"id": 2, "name": "B, c", "v": "1.0"}]}
```
```
{"users":[2]{id,name,v}:
1,Ada,1.0
2,"B, c","1.0"
}
```

**It checks itself in every call.** It reads its own output again and compares it with the input: every value in its exact spelling. When one thing is missing, or the input is broken, larger than 20 MB or of another kind, it prints the input unchanged and says why on the standard error. JSON loses only the space outside of strings.

**Nothing is switched on** before the benchmark has proven it in whole jobs. [The exam it took so far](EXAM.md).

`./build.sh` (Docker) builds the program that a release publishes, `dist/flavors`, and prints its SHA-256. That hash stands in `units/flavors.toml`, so a change of the source needs a new hash in the same commit. To try it: `setsuzoku unit add units/flavors.toml --from flavors/dist/flavors`.

Tests: `cargo test --locked`. For 19 real files: `./corpus/fetch.sh && cargo test --release -- --ignored`.
