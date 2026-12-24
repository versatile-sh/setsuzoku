#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/../Cargo.toml")
program=${1:-$here/../dist/$name}
store=$(mktemp -d)
export "$(printf %s "$name" | tr a-z A-Z)_HOME=$store"
trap 'rm -rf "$store"' EXIT
file=$store/text
seq 1 20 > "$file"

say() { printf '\n$ %s %s\n' "$name" "$*"; "$program" "$@"; }
result() { printf '\ncat gives %s lines, wc -l gives: %s\n' "$("$program" run -- cat "$file" < /dev/null | wc -l)" "$("$program" run -- wc -l "$file" < /dev/null)"; }

before=$(sha256sum "$program")
say unit add "$here/first-lines.toml" --from "$here/first-lines"
say unit add "$here/count-lines.toml" --from "$here/count-lines"
result
say table use "$here/table-1.tsv" --invented
result
say explain -- cat "$file"
say table use "$here/table-2.tsv" --invented
result
say explain -- cat "$file"
say back
result
say log
[ "$before" = "$(sha256sum "$program")" ] && printf '\nThe program is the same file as before: no new build.\n'
