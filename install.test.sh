#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml")
archive=$name-linux-$(uname -m).tar.gz
place=$(mktemp -d)
unset XDG_DATA_HOME "$(echo "$name" | tr '[:lower:]' '[:upper:]')_HOME"
trap 'rm -rf "$place"' EXIT
mkdir "$place/home" "$place/release"
cp "$here/dist/$archive" "$here/dist/checksums.txt" "$place/release/"

install() { env HOME="$place/home" INSTALL_FROM="file://$1" PATH="$place/home/.local/bin:$PATH" sh "$here/install.sh"; }
wrong() {
    echo "FAILED: $1"
    exit 1
}

mkdir "$place/changed"
cp "$place/release/"* "$place/changed/"
printf x >> "$place/changed/$archive"
if install "$place/changed" 2> "$place/said"; then wrong "a changed download was installed"; fi
grep -q "has not the hash" "$place/said" || wrong "a changed download gets another message"
if install "$place/nothing" 2> "$place/said"; then wrong "a missing release was installed"; fi
grep -q "there is no file at" "$place/said" || wrong "a missing release gets another message"
mkdir "$place/other"
printf '#!/bin/sh\necho Darwin\n' > "$place/other/uname"
chmod +x "$place/other/uname"
if env HOME="$place/home" PATH="$place/other:$PATH" sh "$here/install.sh" 2> "$place/said"; then wrong "it installs on a Mac"; fi
grep -q "there is no program for Darwin" "$place/said" || wrong "another system gets another message"
[ -z "$(ls -A "$place/home")" ] || wrong "a failed installation left something behind"

install "$place/release" > "$place/said"
install "$place/release" > "$place/again"
cmp "$place/said" "$place/again" || wrong "the second installation says something else"
grep -q "is in $place/home/.local/bin" "$place/said" || wrong "it does not say where the program is"
cd "$place/home/.$name/start"
export HOME="$place/home" PATH="$place/home/.local/bin:$PATH"
cmp "$(command -v "$name")" "$here/dist/$name" || wrong "another program was installed"
"$name" table use table.tsv > /dev/null
"$name" unit add units/wc-short.toml > /dev/null
"$name" list | grep -q "wc-short.lines" || wrong "the installed descriptions do not work"
[ -f start.tsv ] || wrong "the set of the start is missing"
mkdir -p "$place/earlier/.local/share/$name-start"
env HOME="$place/earlier" INSTALL_FROM="file://$place/release" sh "$here/install.sh" > /dev/null
[ -f "$place/earlier/.local/share/$name-start/table.tsv" ] && [ ! -e "$place/earlier/.$name" ] ||
    wrong "the folder of an earlier install is not kept in use"
echo "ok: a changed or missing download installs nothing, and a good one works from its own folder"
