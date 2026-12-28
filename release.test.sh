#!/bin/sh
# Every refusal of release.sh, without a tag, without GitHub and without a container.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
version=$(sh "$here/release.sh" version)
place=$(mktemp -d)
trap 'rm -rf "$place"' EXIT
mkdir "$place/bin"
wrong() {
    echo "FAILED: $1"
    exit 1
}

cat > "$place/bin/gh" <<'GH'
#!/bin/sh
case $2 in
    */git/ref/heads/main) echo '{"object":{"sha":"aaaa"}}' ;;
    */check-runs*) printf '{"check_runs":%s}' "$CHECKS" ;;
    */releases/tags/*)
        case $RELEASE in
            none) echo 'gh: Not Found (HTTP 404)' >&2 && exit 1 ;;
            down) echo 'gh: Server Error (HTTP 500)' >&2 && exit 1 ;;
            *) echo '{}' ;;
        esac
        ;;
    *) exit 1 ;;
esac
GH
chmod +x "$place/bin/gh"

of() { printf '{"app":{"slug":"%s"},"conclusion":%s}' "$1" "$2"; }
green="[$(of github-actions '"success"')]"
check() { # tag commit checks release
    env PATH="$place/bin:$PATH" GITHUB_REPOSITORY=versatile-sh/setsuzoku CHECKS="$3" RELEASE="$4" \
        sh "$here/release.sh" check "$1" "$2" > "$place/said" 2>&1
}
refuses() { # words tag commit checks release
    words=$1
    shift
    if check "$@"; then wrong "it let through what should say: $words"; fi
    grep -q "$words" "$place/said" || wrong "it says $(cat "$place/said") and not: $words"
}

refuses "is not the version" v9.9.9 aaaa "$green" none
refuses "is not the newest commit of main" "v$version" bbbb "$green" none
refuses "main is not green" "v$version" aaaa "[$(of github-actions '"failure"')]" none
refuses "main is not green" "v$version" aaaa "[$(of github-actions null)]" none
refuses "main is not green" "v$version" aaaa "[]" none
refuses "main is not green" "v$version" aaaa "[$(of another-app '"success"')]" none
refuses "exists already" "v$version" aaaa "$green" there
refuses "cannot tell whether the release" "v$version" aaaa "$green" down
check "v$version" aaaa "$green" none || wrong "a release that is in order is refused: $(cat "$place/said")"
[ -n "$(sh "$here/release.sh" notes)" ] || wrong "CHANGELOG.md has no entry for $version"

# A stand-in for flavors/, whose build only writes a file.
stand=$place/stand
mkdir -p "$stand/flavors" "$stand/units"
cp "$here/release.sh" "$here/Cargo.toml" "$stand/"
flavors() { env GITHUB_REPOSITORY=versatile-sh/setsuzoku sh "$stand/release.sh" flavors > "$place/said" 2>&1; }
flavors || wrong "without flavors/ the step does something: $(cat "$place/said")"
[ ! -e "$stand/dist" ] || wrong "without flavors/ a file was made"
: > "$stand/flavors/Cargo.toml"
cat > "$stand/flavors/build.sh" <<'BUILD'
dist=$(dirname "$0")/dist
mkdir -p "$dist" && printf program > "$dist/flavors" && printf second > "$dist/lists" && printf licences > "$dist/LIBRARIES.txt"
BUILD
address="{release}/setsuzoku-flavors-linux-x86_64"
unit() { printf '[source]\nkind = "file"\nurl = "%s"\nhash = "%s"\n' "$1" "$2" > "$stand/units/${3:-flavors}.toml"; }
right=$(printf program | sha256sum | cut -d ' ' -f 1)
stops() { # words
    if flavors; then wrong "it let through what should say: $1"; fi
    grep -q "$1" "$place/said" || wrong "it says $(cat "$place/said") and not: $1"
    [ ! -e "$stand/dist/setsuzoku-flavors-linux-x86_64" ] || wrong "a refused program is in dist/"
}
stops "no units/flavors.toml"
unit "$address" "$(printf other | sha256sum | cut -d ' ' -f 1)"
stops "has the SHA-256 $right"
unit "${address%/*}/another" "$right"
stops "does not name $address"
unit "https://github.com/versatile-sh/setsuzoku/releases/download/v$version/setsuzoku-flavors-linux-x86_64" "$right"
stops "does not name $address"
unit "$address" "$right"
stops "no unit file names the program lists"
second=${address%/*}/setsuzoku-lists-linux-x86_64
unit "$second" "$right" lists
stops "the built lists has the SHA-256"
unit "${address%/*}/another" "$right" lists
stops "units/lists.toml does not name $second"
unit "$second" "$(printf second | sha256sum | cut -d ' ' -f 1)" lists
unit "https://github.com/someone/else/releases/download/v1/tool" "$right" other
flavors || wrong "a program with the right hash is refused: $(cat "$place/said")"
(cd "$stand/dist" && sha256sum --check --status checksums.txt) || wrong "checksums.txt does not fit the program"
grep -q setsuzoku-lists-linux-x86_64 "$stand/dist/checksums.txt" || wrong "the second program is not published"
[ ! -e "$stand/dist/setsuzoku-other-linux-x86_64" ] || wrong "the program of somebody else is published"
grep -q setsuzoku-flavors-LIBRARIES.txt "$stand/dist/checksums.txt" || wrong "the licences of the program are not published"
echo "ok: release.sh refuses another tag, an old or red main, a release that exists and another flavors program"
