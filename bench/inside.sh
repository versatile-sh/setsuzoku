set -eu
mkdir -p "$HOME"
git config --global --add safe.directory '*'
u=/store/units
export AI_TOOL_SELECT_HOME=/tmp/store
cp -r /store "$AI_TOOL_SELECT_HOME"
ai-tool-select renew > /dev/null
for f in rtk.git-log rtk.git-diff rtk.grep toon.json html-to-markdown.page ast-grep.outline esbuild.js-minify; do
    ai-tool-select switch $f on > /dev/null
done
run="ai-tool-select run --"
json=/in/vega/data/barley.json
page=/in/pydocs/python-3.13.7-docs-html/library/json.html
show() { printf '\n== %s\n' "$1"; shift; timing "$ROUNDS" "$@"; }

cd /in/flask
show "the wrapper alone" "true" /bin/true --- "true through the wrapper" $run /bin/true \
    --- "one hook call, no match" sh -c 'echo "{\"session_id\":\"s\",\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"make\"}}" | exec ai-tool-select hook before' \
    --- "the shell of that line alone" sh -c 'echo "{\"session_id\":\"s\",\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"make\"}}" | exec cat'
show "git log -n 20" "git" git log -n 20 --- "rtk" "$u/rtk@1.4.0/files/rtk" git log -n 20 --- "rtk through the wrapper" $run git log -n 20
show "git diff of src over 40 commits" "git" git diff HEAD~40 HEAD -- src \
    --- "rtk" "$u/rtk@1.4.0/files/rtk" git diff HEAD~40 HEAD -- src --- "rtk through the wrapper" $run git diff HEAD~40 HEAD -- src \
    --- "difftastic" env GIT_EXTERNAL_DIFF="$u/difftastic@0.72.0/files/difft --display=inline --color=never" git diff HEAD~40 HEAD -- src
show "grep in one file" "grep" grep -n def src/flask/app.py --- "rtk" "$u/rtk@1.4.0/files/rtk" grep -n def src/flask/app.py \
    --- "rtk through the wrapper" $run grep -n def src/flask/app.py
show "a Python file, $(wc -c < src/flask/app.py) bytes" "cat" cat src/flask/app.py --- "ast-grep outline" "$u/ast-grep@0.51.4/files/package/ast-grep" outline src/flask/app.py \
    --- "ast-grep through the wrapper" $run cat src/flask/app.py --- "rtk read" "$u/rtk@1.4.0/files/rtk" read src/flask/app.py
show "a JSON file, $(wc -c < $json) bytes" "cat" cat $json --- "jq -c" "$u/jq@1.8.1/files/jq" -c . $json \
    --- "toon" node "$u/toon@4.4.0/files/package/bin/toon.mjs" $json --- "toon through the wrapper" $run cat $json
show "a JavaScript file, $(wc -c < /in/express/lib/response.js) bytes" "cat" cat /in/express/lib/response.js \
    --- "esbuild --minify" "$u/esbuild@0.28.2/files/package/bin/esbuild" --minify --log-level=warning /in/express/lib/response.js \
    --- "esbuild through the wrapper" $run cat /in/express/lib/response.js
show "a web page, $(wc -c < $page) bytes" "cat" sh -c "exec cat < $page" --- "html-to-markdown" sh -c "exec $u/html-to-markdown@2.5.3/files/html2markdown < $page" \
    --- "html-to-markdown through the wrapper" $run cat $page
show "start of a session" "true" /bin/true \
    --- "caveman" env CLAUDE_PLUGIN_ROOT="$u/caveman@5.1.0/files" CAVEMAN_DEFAULT_MODE=caveman node "$u/caveman@5.1.0/files/src/hooks/caveman-activate.js" \
    --- "ponytail" env CLAUDE_PLUGIN_ROOT="$u/ponytail@5.4.0/files" node "$u/ponytail@5.4.0/files/hooks/ponytail-activate.js"
