#!/bin/sh
# Installs Setsuzoku 0.3.0 with its public commands. The table switches on what is proven by itself; the loop and the two
# yeses add what sessions/overall-usual-start/README.md names. The smaller start stays off. The map is made before the clock
# starts, as for every session on a project but the first one. Setsuzoku checks the hash of every download itself. The
# script fails when anything else is on than the seventeen functions of that page.
set -e
units=/inputs/setsuzoku/units
parts=/work/setsuzoku/parts
mkdir -p /work/setsuzoku/bin "$parts"
cp /inputs/setsuzoku/setsuzoku /work/setsuzoku/bin/
sha256sum /inputs/wheel_*/* /inputs/ripgrep_archive/* | while read -r hash file; do
  url=$(grep -B1 "$hash" "$units/graphify.toml" | sed -n 's/^url = "\(.*\)"$/\1/p')
  ln -s "$file" "$parts/${url##*/}"
done
ln -s /inputs/html_to_markdown/* "$parts/html-to-markdown_Linux_x86_64.tar.gz"
setsuzoku table use /inputs/setsuzoku/table.tsv
setsuzoku unit add "$units/graphify.toml" --from "$parts"
setsuzoku unit add "$units/jq.toml" --from /inputs/jq/*
for unit in flavors page lists changes search history paths joined blame; do
  setsuzoku unit add "$units/$unit.toml" --from "$(echo /inputs/own_$unit/*)"
done
setsuzoku unit add "$units/html-to-markdown.toml" --from "$parts/html-to-markdown_Linux_x86_64.tar.gz"
for way in lists.find lists.ls changes.diff changes.show search.grep search.git-grep search.rg history.log paths.ls-files joined.lines blame.lines; do
  setsuzoku switch "$way" on
done
setsuzoku accept 'html-to-markdown.pasted-page: 12 of 568 link addresses and 8 of 1,002 paragraph starts are missing'
setsuzoku accept 'page.pasted-page: 13 of 1,134 paragraph starts are missing'
setsuzoku setup --yes
setsuzoku list | tee /work/setsuzoku/list.txt >&2
on=$(sed -n 's/^on  \([^ ]*\) .*/\1/p' /work/setsuzoku/list.txt | LC_ALL=C sort | tr '\n' ' ')
test "$on" = "blame.lines changes.diff changes.show flavors.json graphify.how-reaches graphify.what-breaks history.log html-to-markdown.pasted-page joined.lines jq.pasted-json lists.find lists.ls page.pasted-page paths.ls-files search.git-grep search.grep search.rg "
sh /inputs/overall-usual-start-side/hand-over.sh setsuzoku paste
if [ -z "$PASTED" ]; then
  setsuzoku map make "$SETSUZOKU_HOME"/units/graphify@*/unit.toml /work/repo
  test -f "$SETSUZOKU_HOME"/maps/graphify/*/map/graph.json
fi
test -z "$(git status --short)"
