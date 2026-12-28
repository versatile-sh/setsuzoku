#!/bin/sh
# pack.sh         makes the npm package, the plugin of Claude Code and the Homebrew formula from the archives in dist/
# pack.sh pin     writes the version and the hash of that plugin into .claude-plugin/marketplace.json, before a release
# pack.sh check   refuses when marketplace.json names another plugin than the one in dist/
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)
version=$(sh "$here/release.sh" version)
image=$(sed -n 's/^image=//p' "$here/build.sh")
dist=${DIST:-$here/dist}
market=${MARKETPLACE:-$here/.claude-plugin/marketplace.json}
plugin=$name-claude-plugin.zip
others="$name-npm.tgz $plugin $name.rb"
address=https://github.com/versatile-sh/$name/releases/download/v$version/$plugin

hash_of() { sha256sum "$dist/$1" | cut -d ' ' -f 1; }

case ${1:-} in
    '')
        docker run --rm --network none --user "$(id -u):$(id -g)" --volume "$here/packaging:/packaging:ro" \
            --volume "$dist:/dist" "$image" python3 -I /packaging/pack.py /packaging /dist "$version"
        cd "$dist"
        for one in $others; do
            { grep -v " $one\$" checksums.txt || true; } > checksums.new
            sha256sum "$one" >> checksums.new
            mv checksums.new checksums.txt
        done
        ls -l $others
        ;;
    pin)
        sed -i -e "s|\"url\": \"[^\"]*/$plugin\"|\"url\": \"$address\"|" \
            -e "s|\"sha256\": \"[0-9a-f]*\"|\"sha256\": \"$(hash_of "$plugin")\"|" "$market"
        ;;
    check)
        if ! grep -qF "\"$address\"" "$market" || ! grep -qF "\"$(hash_of "$plugin")\"" "$market"; then
            echo "marketplace.json does not name $address with the SHA-256 $(hash_of "$plugin")." >&2
            echo "Run ./build.sh, ./packaging/pack.sh and ./packaging/pack.sh pin, and commit the file." >&2
            exit 1
        fi
        echo "ok: marketplace.json names the plugin of this release"
        ;;
    *) sed -n '2,4s/^# //p' "$0" >&2 && exit 2 ;;
esac
