set -eu
wrong() { echo "FAILED: $1" && exit 1; }
mkdir -p "$HOME" /tmp/work /tmp/archive /tmp/bin
cd /tmp/work
export npm_config_prefix="$HOME/npm" npm_config_update_notifier=false npm_config_cache=/tmp/cache
PATH="$HOME/npm/bin:$PATH"
tar -xzf "/dist/setsuzoku-linux-$(uname -m).tar.gz" -C /tmp/archive
(cd /dist && sha256sum --check --status checksums.txt) || wrong "checksums.txt does not fit"

npm install -g /dist/setsuzoku-npm.tgz > /tmp/said 2>&1 || wrong "npm: $(cat /tmp/said)"
if grep -qi "script" /tmp/said; then wrong "npm speaks of a script: $(cat /tmp/said)"; fi
package="$HOME/npm/lib/node_modules/setsuzoku"
cmp "$package/Linux-$(uname -m)/setsuzoku" /tmp/archive/setsuzoku || wrong "npm brings another program"
if grep -q '"scripts"\|ependencies"' "$package/package.json"; then wrong "the package has scripts or dependencies"; fi
version=$(setsuzoku --version)
[ "$version" = "$(/tmp/archive/setsuzoku --version)" ] || wrong "npm says $version"
setsuzoku unit add wc-short > /dev/null
setsuzoku table use > /dev/null
setsuzoku list | grep -q "wc-short.lines" || wrong "the description of the package does not work"
[ "$(setsuzoku gain)" = "Nothing was counted yet." ] || wrong "gain says $(setsuzoku gain)"
setsuzoku setup --yes --anyway > /dev/null
grep -q "$package/Linux-$(uname -m)/setsuzoku" "$HOME/.claude/settings.json" || wrong "the hooks name another program"
setsuzoku removal --yes > /dev/null && npm uninstall -g setsuzoku > /dev/null 2>&1
[ ! -e "$HOME/.claude/settings.json" ] && [ ! -e "$package" ] && [ ! -e "$HOME/npm/bin/setsuzoku" ] || wrong "npm leaves something"
echo 'for (const [name, value] of [["platform", process.env.SYSTEM], ["arch", process.env.CPU]])
    Object.defineProperty(process, name, { value });' > /tmp/another.cjs
for system in "darwin arm64" "freebsd x64" "linux ia32"; do
    if env SYSTEM="${system% *}" CPU="${system#* }" NODE_OPTIONS="--require /tmp/another.cjs" npm install -g /dist/setsuzoku-npm.tgz > /tmp/said 2>&1; then wrong "npm installs on $system"; fi
    grep -q "EBADPLATFORM" /tmp/said || wrong "npm says on $system: $(cat /tmp/said)"
    [ ! -e "$package" ] || wrong "npm left a broken install on $system"
done
echo "ok: npm installs the program of the release, removes it, and refuses another system"

python3 -c 'import zipfile; zipfile.ZipFile("/dist/setsuzoku-claude-plugin.zip").extractall("/tmp/plugin")'
chmod +x /tmp/plugin/Linux-*/setsuzoku /tmp/plugin/bin/setsuzoku
cmp "/tmp/plugin/Linux-$(uname -m)/setsuzoku" /tmp/archive/setsuzoku || wrong "the plugin brings another program"
[ "$(/tmp/plugin/bin/setsuzoku --version)" = "$version" ] || wrong "the command of the plugin does not start"
export CLAUDE_PLUGIN_DATA=/tmp/data
hook() { printf '{"session_id":"s"}' | sh /tmp/plugin/hooks/hook.sh "$1" 2>&1; }
[ -z "$(hook start)$(hook after)$(hook prompt)$(hook skill)" ] || wrong "a hook speaks although nothing is on"
[ -e "$HOME/.setsuzoku/sessions/s" ] || wrong "the hook of the plugin does not reach the program"
fresh() { SETSUZOKU_HOME=/tmp/fresh hook start; }
fresh | grep -q '"systemMessage".*setsuzoku start' || wrong "a new install does not hear the one command"
[ -z "$(fresh)" ] || wrong "the plugin names the one command more than once"
if SETSUZOKU_HOME=/tmp/fresh /tmp/plugin/bin/setsuzoku start > /tmp/said 2>&1; then wrong "without a network the start counts as done"; fi
grep -q "17 ways" /tmp/said || wrong "the set did not come with the plugin: $(cat /tmp/said)"
printf '#!/bin/sh\necho Darwin\n' > /tmp/bin/uname && chmod +x /tmp/bin/uname
PATH="/tmp/bin:$PATH"
hook start | grep -q "holds no program for this computer" || wrong "nobody hears why the plugin does nothing"
[ -z "$(hook start)$(hook after)" ] || wrong "the plugin says it more than once"
if /tmp/plugin/bin/setsuzoku gain 2> /tmp/said; then wrong "a missing program counts as success"; fi
grep -q "there is no program for Darwin" /tmp/said || wrong "the command says $(cat /tmp/said)"
echo "ok: the plugin holds the program of the release, and without a program its hooks change nothing"
