#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
. scripts/look-where-rust-and-homebrew-are-installed.sh

if [ "${1:-}" != while-no-other-run-builds ]; then
    mkdir -p target/apple
    exec lockf -k target/apple/one-run-at-a-time.lock sh scripts/build-core.sh while-no-other-run-builds
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo was not found. Install Rust from https://rustup.rs, then build again." >&2
    exit 1
fi

join_so_that_no_build_links_half_a_library() {
    joining=target/apple/libsapiens_core.a.joining
    trap 'rm -f "$joining"' EXIT
    lipo -create "$@" -output "$joining"
    mv -f "$joining" target/apple/libsapiens_core.a
}

set --
for arch in ${ARCHS:-$(uname -m)}; do
    case "$arch" in
        arm64) target=aarch64-apple-darwin ;;
        x86_64) target=x86_64-apple-darwin ;;
        *) echo "error: no Rust target is known for the architecture '$arch'." >&2; exit 1 ;;
    esac
    if ! cargo build --release --locked --package sapiens-core --target "$target"; then
        echo "error: the core did not build for $target. If the target is missing, run: rustup target add $target" >&2
        exit 1
    fi
    set -- "$@" "target/$target/release/libsapiens_core.a"
done

join_so_that_no_build_links_half_a_library "$@"
