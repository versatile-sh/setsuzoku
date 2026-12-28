#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
kept=${BUILD_FOLDER:-$here/target/box}
image=rust@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d
target=x86_64-unknown-linux-musl
mkdir -p "$kept/cargo" "$kept/rustup" "$here/dist"

box() {
    docker run --rm --user "$(id -u):$(id -g)" ${CPUS:+--cpuset-cpus "$CPUS"} --cpu-shares 256 --memory 6g \
        --volume "$here:/src:ro" --volume "$kept:/kept" --workdir /src \
        --env HOME=/kept --env CARGO_HOME=/kept/cargo --env RUSTUP_HOME=/kept/rustup --env CARGO_TARGET_DIR=/kept/target \
        --env RUSTUP_TOOLCHAIN=stable --env PATH=/kept/cargo/bin:/usr/local/cargo/bin:/usr/bin:/bin "$@"
}

version=$(docker run --rm "$image" rustc --version | cut -d ' ' -f 2)
box --env RUSTUP_TOOLCHAIN="$version" "$image" sh -euc "
    [ -x /kept/cargo/bin/rustup ] || { mkdir -p /kept/cargo/bin; cp /usr/local/cargo/bin/* /kept/cargo/bin/; }
    rustup toolchain install --profile minimal --target $target $version
    cargo fetch --locked"
box --env RUSTUP_TOOLCHAIN="$version" --network none "$image" cargo build --release --locked --offline --target "$target"
find "$kept/target/$target/release" -maxdepth 1 -type f -perm -u+x -exec cp {} "$here/dist/" ';'
box --env RUSTUP_TOOLCHAIN="$version" --network none "$image" sh -euc "
    cargo tree --locked --offline --edges normal --prefix none --target $target --format '{p} {l}' |
        grep -v '^flavors ' | grep -v '(\*)' | sort -u | while read -r crate number licence; do
        printf '==== %s %s, %s\n\n' \"\$crate\" \"\${number#v}\" \"\$licence\"
        for file in /kept/cargo/registry/src/*/\"\$crate-\${number#v}\"/*; do
            case \${file##*/} in LICENSE-APACHE | UNLICENSE) ;; LICENSE* | COPYING*) cat \"\$file\" && echo ;; esac
        done
    done
    printf '==== The Rust standard library %s, Apache-2.0 OR MIT, The Rust Project Developers, https://thanks.rust-lang.org\n\n' $version
    printf '==== musl, MIT, Copyright 2005-2020 Rich Felker, et al.\n'" > "$here/dist/LIBRARIES.txt"

(cd "$here/dist" && sha256sum -- *)
