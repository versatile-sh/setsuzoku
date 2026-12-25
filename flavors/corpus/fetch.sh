#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$here/files"
grep -v '^#' "$here/corpus.tsv" | while read -r kind name hash address; do
    place=$here/files/$name.$kind
    [ -f "$place" ] || curl -fsSL --proto '=https' --max-time 120 -o "$place" "$address"
    echo "$hash  $place" | sha256sum --check --quiet
done
