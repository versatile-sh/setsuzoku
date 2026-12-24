#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
program=${1:-$here/../dist/ensemble}
ENSEMBLE_HOME=$(mktemp -d)
export ENSEMBLE_HOME
trap 'rm -rf "$ENSEMBLE_HOME"' EXIT
file=$ENSEMBLE_HOME/text
seq 1 20 > "$file"

say() { printf '\n$ ensemble %s\n' "$*"; "$program" "$@"; }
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
