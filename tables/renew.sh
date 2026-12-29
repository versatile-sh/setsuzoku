#!/bin/sh
set -eu
results=${1:?the folder results of ai-tool-bench}
cd "$(dirname "$0")/.."
new=$(mktemp)
trap 'rm -f "$new"' EXIT
cargo run --quiet --locked -- table make "$results" --units units > "$new"
cp "$new" tables/today.tsv
node tables/start.mjs "$results"
SCREEN_PICTURES=1 cargo test --quiet --locked the_pictures_of_the_screen
cd docs/assets/src
npm ci --ignore-scripts --silent
node pages.mjs
npm run build --silent
echo "Now run cargo test. It says what a person has to look at: a new switch, or a first minute that is out of date."
