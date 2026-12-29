#!/bin/sh
set -eu
name=setsuzoku

usage() {
    cat <<TEXT
Install $name for Linux on an x86-64 or arm64 processor.

  curl -fsSLO https://raw.githubusercontent.com/versatile-sh/$name/main/install.sh
  less install.sh && sh install.sh

It downloads one archive of the newest release, checks its SHA-256, and writes two places:
  ~/.local/bin/$name  the program (INSTALL_BIN names another folder)
  ~/.$name/start/  the table and the descriptions of the tools
                   (~/.local/share/$name-start/ stays in use when an earlier install made it)
It needs curl, tar and sha256sum. It never needs sudo and changes no other file.
INSTALL_VERSION=v1.2.3 takes that release.

To take it away: $name removal --yes, then delete the program, the folder ~/.$name and, from an earlier version,
~/.local/share/$name and ~/.local/share/$name-start. ~/.$name also holds the ledger and its page.
TEXT
}

stop() {
    printf '%s was not installed: %s\n' "$name" "$*" >&2
    exit 1
}

case ${1:-} in
    '') ;;
    -h | --help) usage && exit 0 ;;
    *) usage >&2 && exit 2 ;;
esac

archive=$name-linux-$(uname -m).tar.gz
releases=https://github.com/versatile-sh/$name/releases
from=${INSTALL_VERSION:+$releases/download/$INSTALL_VERSION}
from=${INSTALL_FROM:-${from:-$releases/latest/download}}
bin=${INSTALL_BIN:-${HOME:?HOME is not set}/.local/bin}
start=$HOME/.local/share/$name-start
[ -d "$start" ] || start=$HOME/.$name/start

case "$(uname -s) $(uname -m)" in
    "Linux x86_64" | "Linux aarch64") ;;
    *) stop "there is no program for $(uname -s) on $(uname -m). It runs on Linux, x86-64 and arm64" ;;
esac
for program in curl tar sha256sum; do
    command -v "$program" > /dev/null || stop "$program is missing"
done

new=$(mktemp -d)
trap 'rm -rf "$new"' EXIT
curl -fsSL -o "$new/$archive" "$from/$archive" || stop "there is no file at $from/$archive"
curl -fsSL -o "$new/checksums.txt" "$from/checksums.txt" || stop "there is no file at $from/checksums.txt"
(cd "$new" && grep " $archive\$" checksums.txt | sha256sum --check --status) || stop "the download has not the hash of the release"
mkdir "$new/files"
tar -xzf "$new/$archive" -C "$new/files" || stop "the archive is broken"
"$new/files/$name" --version > /dev/null || stop "the program does not run here"

mkdir -p "$bin" "$start/units" || stop "cannot write to $bin and $start"
cp "$new/files/$name" "$bin/.$name.new"
mv -f "$bin/.$name.new" "$bin/$name"
cp -r "$new/files/units" "$new/files/table.tsv" "$new/files/LICENSE" "$new/files/LIBRARIES.txt" "$start/"
[ ! -f "$new/files/start.tsv" ] || cp "$new/files/start.tsv" "$start/"

printf '%s is in %s\n' "$("$bin/$name" --version)" "$bin"
case ":$PATH:" in
    *":$bin:"*) ;;
    *) printf 'This folder is not in your PATH. Add this line to the file of your shell:\n  export PATH="%s:$PATH"\n' "$bin" ;;
esac
cat <<TEXT
It calls nothing yet. One command shows what we recommend, asks, and sets it up:
  $name start
TEXT
