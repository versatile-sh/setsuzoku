set -euo pipefail
mkdir -p "$HOME" /tmp/work /tmp/log
cp -r /store /tmp/store
ANTHROPIC_API_KEY=$(echo none)
export ANTHROPIC_API_KEY DISABLE_AUTOUPDATER=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
export GIT_AUTHOR_DATE="2026-01-02T03:04:05Z" GIT_COMMITTER_DATE="2026-01-02T03:04:05Z"

cd /tmp/work
git init -q .
git config user.name test
git config user.email test@example.invalid
mkdir -p src/deep
{ echo "// the first remark"; for n in $(seq 1 60); do echo "function step$n(value) {  return value + $n;  } // remark $n"; done; } > src/app.js
{ echo "import os"; for n in $(seq 1 40); do echo "def step_$n(value):"; echo "    return value + $n"; done; } > src/deep/app.py
node -e 'console.log(JSON.stringify(Array.from({length: 40}, (_, n) => ({id: n, name: "name " + n, open: n % 2 === 0})), null, 2))' > data.json
{ echo "<!doctype html><html><head><title>A page</title></head><body>"; for n in $(seq 1 40); do echo "<p>Text $n with <a href=\"/link/$n\">a link</a></p>"; done; echo "</body></html>"; } > page.html
git add -A
git commit -q -m "first"
sed -i 's/value + 7;/value + 70;/' src/app.js
git commit -q -a -m "second"
sed -i 's/value + 9;/value + 90;/' src/app.js
echo new > new.txt

commands=(
    "wc -l src/app.js" "wc -l data.json"
    "cat data.json" "cat src/app.js" "cat page.html" "cat src/deep/app.py" "head -n 5 src/app.js"
    "git log" "git diff" "git show" "git status" "git branch" "git log --oneline" "git status -sb"
    "ls -R" "ls -la src/deep/.." "ls" "find src" "find . -name '*.py'" "grep -rn step_4 src" "grep -rn nothing src"
    "diff src/app.js src/deep/app.py" "cat missing" "cat data.json | head -n 3" "git status && git diff" "echo done"
)

session() {
    node /bench/script.mjs script "${commands[@]}" > "/tmp/log/$1.json"
    fakemodel "/tmp/log/$1.json" "/tmp/log/$1.log" claude -p "start" --model claude-sonnet-5-6 \
        --permission-mode bypassPermissions --output-format json > "/tmp/log/$1.out" 2> "/tmp/log/$1.err" < /dev/null \
        || cat "/tmp/log/$1.err"
}
answer() { node /bench/script.mjs answer "/tmp/log/$1.log" "$2"; }

failed=0
session warm
session plain
"$NAME" table use /tables/today.tsv > /dev/null
"$NAME" renew > /dev/null
"$NAME" setup --yes > /dev/null
session all
echo "$(ls /tmp/store/units | wc -l) tools and ways are installed, $("$NAME" list | sed -n 3p)"

can=$(cat /tmp/store/plans/* | sed -n 's/^function\t\([^\t]*\).*/\1/p' | sort -u | tr '\n' ' ')
echo "a session can reach only: $can"
[ "$can" = "rtk.wc " ] || { echo "FAILED  it should be rtk.wc alone"; failed=1; }

same=0 changed=0
for at in "${!commands[@]}"; do
    before=$(answer plain "$at") after=$(answer all "$at")
    if [ "$before" = "$after" ]; then
        same=$((same + 1))
        case ${commands[at]} in "wc -l "*) echo "FAILED  ${commands[at]} should come from rtk"; failed=1 ;; esac
    else
        changed=$((changed + 1))
        echo "changed ${commands[at]}: $before -> $after" | head -n 3
        case ${commands[at]} in "wc -l "*) ;; *) echo "FAILED  ${commands[at]} should stay as it is"; failed=1 ;; esac
    fi
done
[ "$(node /bench/script.mjs start /tmp/log/plain.log)" = "$(node /bench/script.mjs start /tmp/log/all.log)" ] \
    || { echo "FAILED  the start of the talk is another one"; failed=1; }
echo "$changed of ${#commands[@]} commands gave the text of a tool, $same came through byte for byte"
exit $failed
