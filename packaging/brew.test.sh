#!/bin/sh
# The Homebrew formula with the real Homebrew, from a tap on this computer and the archives in dist/. For a computer that
# is thrown away afterwards, such as a runner of GitHub, because it installs with the Homebrew that is there.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
brew=$(command -v brew || echo /home/linuxbrew/.linuxbrew/bin/brew)
export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1 HOMEBREW_NO_INSTALL_CLEANUP=1 HOMEBREW_NO_INSTALL_FROM_API=1
HOME=$(mktemp -d)
export HOME
wrong() { echo "FAILED: $1" && exit 1; }

"$brew" tap-new --no-git setsuzoku/try > /dev/null
tap=$("$brew" --repository setsuzoku/try)
mkdir -p "$tap/Formula"
sed "s|https://github.com/versatile-sh/setsuzoku/releases/download/v[^/]*/|file://$here/dist/|" "$here/dist/setsuzoku.rb" > "$tap/Formula/setsuzoku.rb"
"$brew" install --formula setsuzoku/try/setsuzoku
"$brew" test setsuzoku/try/setsuzoku
program=$("$brew" --prefix)/bin/setsuzoku
tar -xzf "$here/dist/setsuzoku-linux-$(uname -m).tar.gz" -C "$HOME" setsuzoku
cmp "$program" "$HOME/setsuzoku" || wrong "Homebrew brings another program"
"$program" unit add wc-short > /dev/null
"$program" table use > /dev/null
"$program" setup --yes --anyway > /dev/null
grep -q "/opt/setsuzoku/bin/setsuzoku" "$HOME/.claude/settings.json" || wrong "the hooks name the folder of one version"
"$program" removal --yes > /dev/null
[ ! -e "$HOME/.claude/settings.json" ] || wrong "a hook is left behind"
"$brew" uninstall setsuzoku/try/setsuzoku
[ ! -e "$program" ] || wrong "the program is left behind"
"$brew" untap setsuzoku/try
echo "ok: Homebrew installs the program of the release and removes it"
