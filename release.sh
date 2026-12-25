#!/bin/sh
# release.sh version          the version of Cargo.toml
# release.sh notes            what CHANGELOG.md says about that version
# release.sh check TAG COMMIT refuses a release that must not happen; needs gh and jq
# release.sh flavors          builds the program of flavors/ into dist/, when there is one
set -eu
here=$(cd "$(dirname "$0")" && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -n 1)
repository=${GITHUB_REPOSITORY:-versatile-sh/$name}

stop() {
    printf 'no release: %s\n' "$*" >&2
    exit 1
}

notes() {
    awk -v head="## $version" '$0 == head { on = 1; next } /^## / { on = 0 } on' "$here/CHANGELOG.md"
}

check() {
    tag=$1 commit=$2
    [ "$tag" = "v$version" ] || stop "the tag $tag is not the version of Cargo.toml, which is $version"
    [ -n "$(notes)" ] || stop "CHANGELOG.md says nothing about $version"

    answer=$(gh api "repos/$repository/git/ref/heads/main") || stop "cannot tell where main is"
    main=$(printf %s "$answer" | jq -r .object.sha)
    [ "$commit" = "$main" ] || stop "$commit is not the newest commit of main, which is $main"
    answer=$(gh api "repos/$repository/commits/$commit/check-runs?check_name=ci-ok&filter=latest") ||
        stop "cannot read the checks of $commit"
    printf %s "$answer" |
        jq -e '[.check_runs[] | select(.app.slug == "github-actions") | .conclusion] | length > 0 and all(. == "success")' \
            > /dev/null || stop "main is not green: ci-ok has not succeeded on $commit"

    if answer=$(gh api "repos/$repository/releases/tags/$tag" 2>&1); then
        stop "the release $tag exists already, and a release is never overwritten"
    fi
    case $answer in
        *"HTTP 404"*) ;;
        *) stop "cannot tell whether the release $tag exists: $answer" ;;
    esac
    echo "ok: $tag can be released from $commit"
}

flavors() {
    [ -f "$here/flavors/Cargo.toml" ] || return 0
    unit=$here/units/flavors.toml asset=$name-flavors-linux-x86_64 texts=$name-flavors-LIBRARIES.txt
    [ -f "$unit" ] || stop "there is a flavors/ and no units/flavors.toml that names its program"
    address=https://github.com/$repository/releases/download/v$version/$asset
    grep -qxF "url = \"$address\"" "$unit" || stop "units/flavors.toml does not name $address"
    pinned=$(sed -n 's/^hash = "\([0-9a-f]\{64\}\)"$/\1/p' "$unit" | head -n 1)
    sh "$here/flavors/build.sh"
    built=$(sha256sum "$here/flavors/dist/flavors" | cut -d ' ' -f 1)
    [ "$built" = "$pinned" ] || stop "the built flavors has the SHA-256 $built, and units/flavors.toml says ${pinned:-nothing}"
    [ -s "$here/flavors/dist/LIBRARIES.txt" ] || stop "flavors/build.sh wrote no LIBRARIES.txt with the licences"
    mkdir -p "$here/dist"
    cp "$here/flavors/dist/flavors" "$here/dist/$asset"
    cp "$here/flavors/dist/LIBRARIES.txt" "$here/dist/$texts"
    (cd "$here/dist" && sha256sum "$asset" "$texts" >> checksums.txt)
    echo "ok: $asset is the program that units/flavors.toml names"
}

case ${1:-} in
    version) echo "$version" ;;
    notes) notes ;;
    check) check "${2:?the tag is missing}" "${3:?the commit is missing}" ;;
    flavors) flavors ;;
    *) sed -n '2,5s/^# //p' "$0" >&2 && exit 2 ;;
esac
