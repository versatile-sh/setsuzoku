#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml")
client=${1:?the program of Claude Code}
fake=${2:?the program cmd/fakemodel of ai-tool-bench}
store=${3:?a folder for all tools, which is filled when it is empty}
image=node@sha256:94e2ee3f505eff24c7ce2b866a6df9285f9652c42c9beefd1070ec3effc13e1f

own=$(printf %s "$name" | tr a-z A-Z)_HOME
if [ ! -d "$store/units" ]; then
    for unit in "$here"/units/*.toml; do env "$own=$store" "$here/dist/$name" unit add "$unit" > /dev/null; done
fi

exec docker run --rm --network none --cpuset-cpus "${CPUS:-0-7}" --cpus 2 --memory 4g --read-only --cap-drop ALL \
    --security-opt no-new-privileges --user "$(id -u):$(id -g)" --tmpfs /tmp:exec --env HOME=/tmp/home --env NAME="$name" \
    --env "$own=/tmp/store" --volume "$store:/store:ro" --volume "$here/tables:/tables:ro" \
    --volume "$here/dist/$name:/bin/$name:ro" \
    --volume "$client:/bin/claude:ro" --volume "$fake:/bin/fakemodel:ro" --volume "$here/bench:/bench:ro" \
    "$image" bash /bench/all-tools-inside.sh
