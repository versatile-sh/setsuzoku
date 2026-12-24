#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml")
built=$here/dist
store=${1:?the folder with the installed tools}
inputs=${2:?the folder with the inputs of ai-tool-bench}
rounds=${3:-40}
busy=$(sed -n 's/^some.*avg60=\([0-9]*\)\..*/\1/p' /proc/pressure/cpu)
if [ "$busy" -ge 10 ]; then
    echo "The computer is too busy for a timing that counts: programs waited for a processor $busy% of the last minute, and 10% is the limit." >&2
    exit 1
fi
image=node@sha256:94e2ee3f505eff24c7ce2b866a6df9285f9652c42c9beefd1070ec3effc13e1f
input() { set -- "$inputs/$1"-*-"$2"; printf %s "$1"; }

exec docker run --rm --network none --cpuset-cpus "${CPUS:-0-7}" --memory 4g --read-only --cap-drop ALL \
    --security-opt no-new-privileges --user "$(id -u):$(id -g)" \
    --tmpfs /tmp:exec --env HOME=/tmp/home --env DO_NOT_TRACK=1 --env ROUNDS="$rounds" --env NAME="$name" \
    --volume "$built/$name:/bin/$name:ro" --volume "$built/timing:/bin/timing:ro" \
    --volume "$store:/store:ro" --volume "$here/bench:/bench:ro" \
    --volume "$(input flask 60):/in/flask:ro" --volume "$(input vega 1):/in/vega:ro" \
    --volume "$(input express 1):/in/express:ro" --volume "$(input pydocs 1):/in/pydocs:ro" \
    "$image" sh /bench/inside.sh
