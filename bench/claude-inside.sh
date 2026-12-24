set -euo pipefail
mkdir -p "$HOME" /tmp/work /tmp/log
cd /tmp/work
seq 1 200 > text
cp text numbers-from-1-to-200
mkdir sub
seq 301 500 > sub/text
printf '%s' '{"note": "mine"}' > /tmp/mine
ANTHROPIC_API_KEY=$(echo none)
export ANTHROPIC_API_KEY DISABLE_AUTOUPDATER=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
failed=0
rules=(--permission-mode bypassPermissions)
start=(claude)

session() {
    name=$1
    shift
    node /bench/script.mjs script "$@" > "/tmp/log/$name.json"
    fakemodel "/tmp/log/$name.json" "/tmp/log/$name.log" "${start[@]}" -p "${prompt:-start}" --model claude-sonnet-5-6 "${rules[@]}" \
        --output-format json > "/tmp/log/$name.out" 2> "/tmp/log/$name.err" < /dev/null || cat "/tmp/log/$name.err"
}
heard() { node /bench/script.mjs heard "/tmp/log/$1.log" "$2"; }
answer() { node /bench/script.mjs answer "/tmp/log/$1.log" "$2"; }
check() {
    if [ "$2" = "$3" ]; then echo "ok      $1"; else echo "FAILED  $1"; printf '  wanted: %s\n  got:    %s\n' "$3" "$2"; failed=1; fi
}

claude --version
plain=$(cat text) lines=$(wc -l numbers-from-1-to-200)
short=$(/demo/first-lines text) counted=$(/demo/count-lines -l numbers-from-1-to-200)

session before "cat text" "wc -l numbers-from-1-to-200"
check "without the setup, cat gives the file" "$(answer before 0)" "$plain"

rules=(--allowedTools "Bash(wc:*)")
session narrow-before "wc -l numbers-from-1-to-200"
rules=(--permission-mode default)
session normal-before "wc -l numbers-from-1-to-200"
rules=(--permission-mode bypassPermissions)
check "without the setup, the normal mode asks nothing about wc" "$(answer narrow-before 0) $(answer normal-before 0)" "$lines $lines"

"$NAME" unit add /demo/first-lines.toml --from /demo/first-lines > /dev/null
"$NAME" unit add /demo/count-lines.toml --from /demo/count-lines > /dev/null
"$NAME" table use /demo/table-1.tsv --invented > /dev/null
cp "$HOME/.claude/settings.json" /tmp/settings 2> /dev/null || : > /tmp/no-settings
"$NAME" setup --yes > /dev/null

session first "cat text" "$NAME table use /demo/table-2.tsv --invented" "cat text" "wc -l numbers-from-1-to-200" "cat text | head -n 1" "cat missing" "cd sub" "cat text" "cd .." "cat text"
check "with table 1, cat gives what the tool gives" "$(answer first 0)" "$short"
check "a new table in the middle of the session changes nothing: cat" "$(answer first 2)" "$short"
check "a new table in the middle of the session changes nothing: wc" "$(answer first 3)" "$lines"
check "a pipe is left alone" "$(answer first 4)" "1"
check "an error is the one of the command" "$(answer first 5)" "$(printf 'Exit code 1\ncat: missing: No such file or directory')"
check "after a change of the folder the tool works in the new one" "$(answer first 7)" "$(/demo/first-lines sub/text)"
check "and in the old one again" "$(answer first 9)" "$short"

session second "cat text" "wc -l numbers-from-1-to-200" "$NAME off" "wc -l numbers-from-1-to-200"
check "a new session follows table 2: cat" "$(answer second 0)" "$plain"
check "a new session follows table 2: wc" "$(answer second 1)" "$counted"
check "off counts at once, in the same session" "$(answer second 3)" "$lines"
"$NAME" on > /dev/null
check "the start of the talk is the same with and without the setup" "$(node /bench/script.mjs start /tmp/log/second.log)" "$(node /bench/script.mjs start /tmp/log/before.log)"

mkdir -p .claude
echo '{"permissions": {"deny": ["Bash(wc:*)"]}}' > .claude/settings.json
session denied "wc -l numbers-from-1-to-200"
rm -r .claude
check "a rule that forbids wc still counts" "$(answer denied 0)" "Permission to use Bash with command wc -l numbers-from-1-to-200 has been denied."
rules=(--allowedTools "Bash(wc:*)")
session narrow "wc -l numbers-from-1-to-200"
check "a rule that allows only wc is enough, and the tool still helps" "$(answer narrow 0)" "$counted"
rules=(--permission-mode default)
session normal "wc -l numbers-from-1-to-200"
check "in the normal mode no question comes, and the tool still helps" "$(answer normal 0)" "$counted"

rules=(--permission-mode bypassPermissions --disallowedTools "Bash(wc:*)")
session line "wc -l numbers-from-1-to-200"
check "a rule on the command line that forbids wc still counts" "$(answer line 0)" "Permission to use Bash with command wc -l numbers-from-1-to-200 has been denied."
rules=(--permission-mode bypassPermissions)

mkdir /tmp/code /tmp/bin
export PATH="/tmp/bin:$PATH"
printf '%s\n' '#!/bin/sh' '[ "$1" = --version ] && echo "box 1" && exit' 'exec /bin/sh "$@"' > /tmp/bin/mapper-box
chmod +x /tmp/bin/mapper-box
cd /tmp/code
echo parse_url > main.c
git init -q . && git add main.c
"$NAME" unit add /demo/mapper.toml --from /demo > /dev/null
"$NAME" switch mapper.what-breaks on > /dev/null
"$NAME" setup --yes > /dev/null
rules_text="This project has a map at " note_text="the map knows it, search" shell_text="search the code itself"

prompt="Fix parse_url"
session other "mapper callers parse_url" "cat main.c"
check "another question hears nothing of the map" "$(heard other "$rules_text") $(heard other "$note_text")" "0 0"
check "and the map does not answer it" "$(answer other 0 | grep -c "$shell_text\|command not found")" 1
prompt="Who calls parse_url, and who calls those?"
session map "mapper callers parse_url" "mapper install" "cat main.c" "cat main.c"
check "a question that fits gets the rules of the map, once" "$(heard map "$rules_text")" 1
check "the map answers in the shell of Claude" "$(answer map 0)" "parse_url is called in: main.c"
check "the map tool can do nothing else there" "$(answer map 1 | tail -n 1)" "Here mapper answers only: callers."
check "its own notes come, and not more than two" "$(heard map "$note_text")" 2
check "the project stays as it was" "$(git status --porcelain)" "A  main.c"
rules=(--permission-mode default)
session asking "mapper callers parse_url"
check "in the normal mode Claude Code still asks before the map tool" "$(answer asking 0 | grep -c "requires approval\|haven't granted\|permission")" 1
rules=(--permission-mode bypassPermissions)
prompt=start
cd /tmp/work

"$NAME" unit add /units/claude-short.toml > /dev/null
tools() { node /bench/script.mjs tools "/tmp/log/$1.log" | sort | tr '\n' ' '; }
skill() { node /bench/script.mjs skill "/tmp/log/$1.log" "$2"; }
size() { node /bench/script.mjs size "/tmp/log/$1.log"; }
less() { if [ "$(size "$1")" -lt "$(size tools-plain)" ]; then echo shorter; else echo "$(size "$1") of $(size tools-plain)"; fi; }
session tools-plain "echo done"
start=("$NAME" claude)
session tools-off "echo done"
check "the start command alone is plain claude" "$(tools tools-off)" "$(tools tools-plain)"
"$NAME" switch claude-short.gentle on > /dev/null
session tools-unused "echo done"
gone="Workflow\|ScheduleWakeup\|ReportFindings\|ListAgents"
check "switched on, only four tools are missing" "$(tools tools-unused)" "$(tools tools-plain | tr ' ' '\n' | grep -vx "$gone" | tr '\n' ' ')"
check "and the first request is shorter" "$(less tools-unused)" shorter
check "a built-in skill is there by name only" "$(skill tools-plain simplify) $(skill tools-unused simplify)" "described named"
mkdir -p .claude/skills/simplify
printf '%s\n' --- 'name: simplify' 'description: The own one of the project' --- Body > .claude/skills/simplify/SKILL.md
printf '%s' '{"skillOverrides": {"loop": "on", "init": "off"}}' > .claude/settings.json
session tools-mine "echo done"
check "a skill or a setting of the person stays" "$(skill tools-mine simplify) $(skill tools-mine loop) $(skill tools-mine init) $(skill tools-mine dataviz)" "described described gone named"
mv .claude /tmp/mine-before
rules+=(--allowedTools Workflow)
session tools-asked "echo done"
check "a tool that the person names stays" "$(tools tools-asked | grep -c Workflow) $(tools tools-asked | grep -c ListAgents)" "1 0"
rules=(--permission-mode bypassPermissions --settings '{"env":{"OWN":"1"}}')
session tools-own "echo \$OWN"
check "with settings of the person nothing is added, and they count" "$(tools tools-own) $(answer tools-own 0)" "$(tools tools-plain) 1"
rules=(--permission-mode bypassPermissions)
"$NAME" switch claude-short.four-tools on > /dev/null
session tools-four "echo done"
check "with the other one only four tools are there" "$(tools tools-four | sed 's/DeferredToolPlaceholder //')" "Bash Edit Read Write "
check "and the first request is shorter again" "$(less tools-four)" shorter
rules+=(--disallowedTools "Write,WebFetch")
session tools-fewer "echo done"
check "a tool that the person forbids is gone there too" "$(tools tools-fewer | sed 's/DeferredToolPlaceholder //')" "Bash Edit Read "
rules=(--permission-mode bypassPermissions)
echo "        first request, in characters: $(size tools-plain) plain, $(size tools-unused) with the gentle start, $(size tools-four) with only four"
check "other commands of claude answer the same" "$("$NAME" claude mcp list 2>&1)" "$(claude mcp list 2>&1)"
start=(claude)

"$NAME" removal --yes > /dev/null
if [ -e /tmp/no-settings ]; then check "removal leaves no settings behind" "$(ls "$HOME/.claude/settings.json" 2>&1 | grep -c 'No such')" 1
else check "removal gives the old settings back" "$(cat "$HOME/.claude/settings.json")" "$(cat /tmp/settings)"; fi
session after "cat text" "wc -l numbers-from-1-to-200"
check "after the removal, wc is the original" "$(answer after 1)" "$lines"
exit $failed
