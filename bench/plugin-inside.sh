set -euo pipefail
mkdir -p "$HOME" /tmp/work /tmp/log /tmp/git/versatile-sh /tmp/tls
export DISABLE_AUTOUPDATER=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
ANTHROPIC_API_KEY=$(echo none)
export ANTHROPIC_API_KEY
failed=0
check() {
    if [ "$2" = "$3" ]; then echo "ok      $1"; else echo "FAILED  $1"; printf '  wanted: %s\n  got:    %s\n' "$3" "$2"; failed=1; fi
}

openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=github.com -addext subjectAltName=DNS:github.com \
    -keyout /tmp/tls/key -out /tmp/tls/certificate 2> /dev/null
export NODE_EXTRA_CA_CERTS=/tmp/tls/certificate GIT_SSL_CAINFO=/tmp/tls/certificate CURL_CA_BUNDLE=/tmp/tls/certificate
git init -q -b main /tmp/source
cp -r /market /tmp/source/.claude-plugin
sum=$(sha256sum /dist/setsuzoku-claude-plugin.zip | cut -d ' ' -f 1)
sed -i "s/\"sha256\": \"[0-9a-f]*\"/\"sha256\": \"$sum\"/" /tmp/source/.claude-plugin/marketplace.json
git -C /tmp/source add .
git -C /tmp/source -c user.name=test -c user.email=test@example.invalid commit -q -m first
git clone -q --bare /tmp/source /tmp/git/versatile-sh/setsuzoku.git
ln -s setsuzoku.git /tmp/git/versatile-sh/setsuzoku
python3 /bench/github.py /dist /tmp/git /tmp/tls/certificate /tmp/tls/key 2> /tmp/log/server &
server=$!
trap 'kill $server' EXIT
sleep 1

cd /tmp/work
seq 1 200 > text
session() {
    name=$1
    shift
    node /bench/script.mjs script "$@" > "/tmp/log/$name.json"
    fakemodel "/tmp/log/$name.json" "/tmp/log/$name.log" claude -p start --model claude-sonnet-5-6 \
        --permission-mode bypassPermissions --output-format json > "/tmp/log/$name.out" 2> "/tmp/log/$name.err" < /dev/null ||
        cat "/tmp/log/$name.err"
}
answer() { node /bench/script.mjs answer "/tmp/log/$1.log" "$2"; }
plain=$(cat text) short=$(/demo/first-lines text)

claude --version
claude plugin validate /tmp/source > /tmp/log/validate || cat /tmp/log/validate
claude plugin marketplace add versatile-sh/setsuzoku || tail -20 /tmp/log/server
cp -r /tmp/source /tmp/wrong
sed -i "s/$sum/$(printf wrong | sha256sum | cut -d ' ' -f 1)/; 0,/\"name\": \"setsuzoku\"/s//\"name\": \"wrong\"/" /tmp/wrong/.claude-plugin/marketplace.json
claude plugin marketplace add /tmp/wrong > /dev/null
check "a plugin with another hash is refused" "$(claude plugin install setsuzoku@wrong > /tmp/log/wrong 2>&1 && echo installed || echo refused)" refused
tail -n 2 /tmp/log/wrong
claude plugin marketplace remove wrong > /dev/null
claude plugin install setsuzoku@setsuzoku || tail -20 /tmp/log/server
root=$(find "$HOME/.claude/plugins/cache" -name plugin.json -path '*setsuzoku*' | head -n 1)
root=${root%/.claude-plugin/plugin.json}
tar -xzf "/dist/setsuzoku-linux-$(uname -m).tar.gz" -C /tmp setsuzoku
check "the plugin holds the program of the release" "$(cmp "$root/Linux-$(uname -m)/setsuzoku" /tmp/setsuzoku && echo same)" same
ls -l "$root/Linux-$(uname -m)/setsuzoku" "$root/bin/setsuzoku" "$root/hooks/hook.sh"

session nothing "cat text" "setsuzoku --version" "setsuzoku gain"
check "nothing is on, and cat gives the file" "$(answer nothing 0)" "$plain"
check "the shell of Claude knows the command of the plugin" "$(answer nothing 1)" "$(/tmp/setsuzoku --version)"
check "nothing was counted" "$(answer nothing 2)" "Nothing was counted yet."
/tmp/setsuzoku unit add /demo/first-lines.toml --from /demo/first-lines > /dev/null
/tmp/setsuzoku table use /demo/table-1.tsv --invented > /dev/null
calls() { grep -c . "$HOME/.setsuzoku/ledger.tsv"; }
session on "cat text"
check "with a way that is on, the hook of the plugin gives the shorter text" "$(answer on 0)" "$short"
check "it is counted once" "$(calls)" 1
cp /tmp/setsuzoku "$HOME/setsuzoku"
"$HOME/setsuzoku" setup --yes > /dev/null
session both "cat text"
check "with the setup too, the answer is the same" "$(answer both 0)" "$short"
check "and it is counted once, not twice" "$(calls)" 2
"$HOME/setsuzoku" removal --yes > /dev/null
check "after the removal the plugin is still there" "$(claude plugin list | grep -c setsuzoku@setsuzoku)" 1
mv "$root/Linux-$(uname -m)" "$root/away"
session gone "cat text"
check "without its program the plugin changes nothing" "$(answer gone 0)" "$plain"
mv "$root/away" "$root/Linux-$(uname -m)"

claude plugin uninstall setsuzoku@setsuzoku
session after "cat text"
check "after the uninstall no hook is left" "$(answer after 0)" "$plain"
claude plugin marketplace remove setsuzoku
check "and the settings name nothing of it" "$(grep -c 'setsuzoku' "$HOME/.claude/settings.json" || true)" 0
exit $failed
