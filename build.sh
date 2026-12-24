#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$here/Cargo.toml")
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
box --env RUSTUP_TOOLCHAIN="$version" --network none "$image" cargo build --release --locked --offline --target "$target" --bins --examples
cp "$kept/target/$target/release/$name" "$kept/target/$target/release/examples/timing" \
    "$kept/target/$target/release/examples/claims" "$here/dist/"
box --env RUSTUP_TOOLCHAIN="$version" --network none "$image" sh -euc "
    cargo tree --locked --offline --edges normal --prefix none --target $target --format '{p} {l}' |
        grep -v '^$name ' | grep -v '(\*)' | sort -u | while read -r crate number licence; do
        printf '==== %s %s, %s\n\n' \"\$crate\" \"\${number#v}\" \"\$licence\"
        for file in /kept/cargo/registry/src/*/\"\$crate-\${number#v}\"/*; do
            case \${file##*/} in LICENSE-APACHE | UNLICENSE) ;; LICENSE* | COPYING*) cat \"\$file\" && echo ;; esac
        done
    done
    printf '==== The Rust standard library %s, Apache-2.0 OR MIT, The Rust Project Developers, https://thanks.rust-lang.org\n\n' $version
    printf '==== musl, MIT, Copyright 2005-2020 Rich Felker, et al.\n\n'
    sed 1,4d /src/LICENSE" > "$here/dist/LIBRARIES.txt"

archive=$name-linux-x86_64.tar.gz
box "$image" sh -euc "
    cp /src/dist/$name /src/dist/LIBRARIES.txt /src/LICENSE /tmp/
    cp -r /src/units /tmp/units
    cp \$(ls /src/tables/*.tsv | tail -n 1) /tmp/table.tsv
    tar --create --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 --directory /tmp \
        $name LIBRARIES.txt LICENSE table.tsv units | gzip -n" > "$here/dist/$archive"
(cd "$here/dist" && sha256sum "$archive" > checksums.txt)
ls -l "$here/dist"
