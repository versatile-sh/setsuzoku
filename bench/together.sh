#!/bin/sh
set -eu
store=${1:?the folder with the installed tools}
inputs=${2:?the folder with the inputs of ai-tool-bench}
image=node@sha256:94e2ee3f505eff24c7ce2b866a6df9285f9652c42c9beefd1070ec3effc13e1f
input() { set -- "$inputs/$1"-*-"$2"; printf %s "$1"; }

exec docker run --rm --interactive --network none --cpuset-cpus "${CPUS:-0-7}" --cpus 2 --memory 2g --read-only --cap-drop ALL \
    --security-opt no-new-privileges --user "$(id -u):$(id -g)" --tmpfs /tmp --env HOME=/tmp --env DO_NOT_TRACK=1 \
    --volume "$store/units:/u:ro" --volume "$(input vega 1):/in/vega:ro" --volume "$(input express 1):/in/express:ro" \
    --volume "$(input flask 60):/in/flask:ro" "$image" sh -s << 'INSIDE'
rtk=/u/rtk@1.4.0/files/rtk jq=/u/jq@1.8.1/files/jq grep=/u/ast-grep@0.51.4/files/package/ast-grep
esbuild=/u/esbuild@0.28.2/files/package/bin/esbuild difft="/u/difftastic@0.72.0/files/difft --display=inline --color=never"
toon() { node /u/toon@4.4.0/files/package/bin/toon.mjs "$@"; }
size() { name=$1; shift; "$@" > /tmp/out 2> /tmp/error; code=$?; printf '%s\t%s bytes\texit %s\t%s\n' "$name" "$(wc -c < /tmp/out)" $code "$(head -n 1 /tmp/error | cut -c1-90)"; }
json=/in/vega/data/barley.json
echo "a JSON file"
size "the file" cat $json
size "jq -c" $jq -c . $json
size "toon" toon $json
$jq -c . $json > /tmp/a.json; size "jq -c, then toon" toon /tmp/a.json
toon $json > /tmp/a.toon; size "toon, then jq -c" $jq -c . /tmp/a.toon
echo; echo "a JavaScript file"
js=/in/express/lib/response.js
size "the file" cat $js
size "esbuild --minify" $esbuild --minify $js
size "ast-grep outline" $grep outline $js
$esbuild --minify $js > /tmp/a.js; size "esbuild, then ast-grep outline" $grep outline /tmp/a.js
echo; echo "git diff"
cd /in/flask; git config --global --add safe.directory '*'
size "git diff" git diff HEAD~40 HEAD -- src/flask/sessions.py
size "rtk" $rtk git diff HEAD~40 HEAD -- src/flask/sessions.py
export GIT_EXTERNAL_DIFF="$difft"
size "difftastic" git diff HEAD~40 HEAD -- src/flask/sessions.py
size "difftastic and rtk" $rtk git diff HEAD~40 HEAD -- src/flask/sessions.py
echo "all that is left: $(cat /tmp/out)"
INSIDE
