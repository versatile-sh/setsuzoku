#!/bin/sh
# The npm package and the plugin in a clean container without network and with an empty home folder.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
image=node@sha256:94e2ee3f505eff24c7ce2b866a6df9285f9652c42c9beefd1070ec3effc13e1f
market=$(mktemp)
cp "$here/.claude-plugin/marketplace.json" "$market"
pack() { env MARKETPLACE="$market" sh "$here/packaging/pack.sh" "$@"; }
sed -i 's/"sha256": "[0-9a-f]*"/"sha256": "00"/' "$market"
if pack check 2> /dev/null; then echo "FAILED: another hash in marketplace.json is let through" && exit 1; fi
pack pin
pack check
exec docker run --rm --network none --read-only --cap-drop ALL --security-opt no-new-privileges \
    --user "$(id -u):$(id -g)" --tmpfs /tmp:exec --env HOME=/tmp/home \
    --volume "$here/dist:/dist:ro" --volume "$here/packaging/inside.sh:/inside.sh:ro" "$image" sh /inside.sh
