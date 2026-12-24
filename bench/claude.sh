#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml")
client=${1:?the program of Claude Code}
fake=${2:?the program cmd/fakemodel of ai-tool-bench}
image=node@sha256:94e2ee3f505eff24c7ce2b866a6df9285f9652c42c9beefd1070ec3effc13e1f

exec docker run --rm --network none --cpuset-cpus "${CPUS:-0-7}" --cpus 2 --memory 4g --read-only --cap-drop ALL \
    --security-opt no-new-privileges --user "$(id -u):$(id -g)" --tmpfs /tmp:exec --env HOME=/tmp/home --env NAME="$name" \
    --volume "$here/dist/$name:/bin/$name:ro" \
    --volume "$client:/bin/claude:ro" --volume "$fake:/bin/fakemodel:ro" \
    --volume "$here/bench:/bench:ro" --volume "$here/demo:/demo:ro" --volume "$here/units:/units:ro" \
    "$image" bash /bench/claude-inside.sh
