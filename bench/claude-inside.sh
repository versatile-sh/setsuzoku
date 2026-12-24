set -euo pipefail
mkdir -p "$HOME" /tmp/work /tmp/log
cd /tmp/work
seq 1 200 > text
cp text numbers-from-1-to-200
mkdir sub
seq 301 500 > sub/text
printf '%s' '{"note": "mine"}' > /tmp/mine
export ANTHROPIC_API_KEY=not-a-key DISABLE_AUTOUPDATER=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
failed=0
rules=(--permission-mode bypassPermissions)

session() {
    name=$1
    shift
    node /bench/script.mjs script "$@" > "/tmp/log/$name.json"
    fakemodel "/tmp/log/$name.json" "/tmp/log/$name.log" claude -p "start" --model claude-sonnet-5-6 "${rules[@]}" \
        --output-format json > "/tmp/log/$name.out" 2> "/tmp/log/$name.err" < /dev/null || cat "/tmp/log/$name.err"
}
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

ai-tool-select unit add /demo/first-lines.toml --from /demo/first-lines > /dev/null
ai-tool-select unit add /demo/count-lines.toml --from /demo/count-lines > /dev/null
ai-tool-select table use /demo/table-1.tsv --invented > /dev/null
cp "$HOME/.claude/settings.json" /tmp/settings 2> /dev/null || : > /tmp/no-settings
ai-tool-select setup --yes > /dev/null

session first "cat text" "ai-tool-select table use /demo/table-2.tsv --invented" "cat text" "wc -l numbers-from-1-to-200" "cat text | head -n 1" "cat missing" "cd sub" "cat text" "cd .." "cat text"
check "with table 1, cat gives what the tool gives" "$(answer first 0)" "$short"
check "a new table in the middle of the session changes nothing: cat" "$(answer first 2)" "$short"
check "a new table in the middle of the session changes nothing: wc" "$(answer first 3)" "$lines"
check "a pipe is left alone" "$(answer first 4)" "1"
check "an error is the one of the command" "$(answer first 5)" "$(printf 'Exit code 1\ncat: missing: No such file or directory')"
check "after a change of the folder the tool works in the new one" "$(answer first 7)" "$(/demo/first-lines sub/text)"
check "and in the old one again" "$(answer first 9)" "$short"

session second "cat text" "wc -l numbers-from-1-to-200" "ai-tool-select off" "wc -l numbers-from-1-to-200"
check "a new session follows table 2: cat" "$(answer second 0)" "$plain"
check "a new session follows table 2: wc" "$(answer second 1)" "$counted"
check "off counts at once, in the same session" "$(answer second 3)" "$lines"
ai-tool-select on > /dev/null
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

ai-tool-select removal --yes > /dev/null
if [ -e /tmp/no-settings ]; then check "removal leaves no settings behind" "$(ls "$HOME/.claude/settings.json" 2>&1 | grep -c 'No such')" 1
else check "removal gives the old settings back" "$(cat "$HOME/.claude/settings.json")" "$(cat /tmp/settings)"; fi
session after "cat text" "wc -l numbers-from-1-to-200"
check "after the removal, wc is the original" "$(answer after 1)" "$lines"
exit $failed
