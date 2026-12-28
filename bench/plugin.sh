#!/bin/sh
# The plugin in the real Claude Code, from `marketplace add` to `uninstall`. Another address answers as github.com, in a
# network without a way out, and gives this repository and the files of dist/.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
client=${1:?the program of Claude Code}
fake=${2:?the program cmd/fakemodel of ai-tool-bench}
image=node@sha256:94e2ee3f505eff24c7ce2b866a6df9285f9652c42c9beefd1070ec3effc13e1f
network=setsuzoku-plugin-$$
docker network create --internal --subnet 10.213.77.0/24 "$network" > /dev/null
trap 'exit 1' INT TERM
trap 'docker network rm "$network" > /dev/null' EXIT

docker run --rm --network "$network" --ip 10.213.77.7 --add-host github.com:10.213.77.7 --cpuset-cpus "${CPUS:-0-7}" \
    --cpus 2 --memory 4g --read-only --cap-drop ALL --security-opt no-new-privileges --user "$(id -u):$(id -g)" \
    --tmpfs /tmp:exec --env HOME=/tmp/home --volume "$client:/bin/claude:ro" --volume "$fake:/bin/fakemodel:ro" \
    --volume "$here/bench:/bench:ro" --volume "$here/dist:/dist:ro" --volume "$here/demo:/demo:ro" \
    --volume "$here/.claude-plugin:/market:ro" "$image" bash /bench/plugin-inside.sh
