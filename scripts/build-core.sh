#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Builds the Rust core's static library for the macOS app to link: one slice per architecture
# Xcode asks for, joined into target/apple/libsapiens_core.a. Run by Xcode before
# compiling; safe to run by hand. Cargo rebuilds only what changed.
set -eu
cd "$(dirname "$0")/.."

# Xcode runs scripts with a bare PATH, so look where Rust is usually installed.
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo was not found. Install Rust from https://rustup.rs, then build again." >&2
    exit 1
fi

slices=""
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
    slices="$slices target/$target/release/libsapiens_core.a"
done

# Xcode runs this script for several targets at once. Each run joins the slices into its own
# file and then moves it into place in one step, so no run ever sees a half-written library.
mkdir -p target/apple
joined="target/apple/libsapiens_core.a.$$"
trap 'rm -f "$joined"' EXIT
# shellcheck disable=SC2086  # the list of slices is meant to be split into words
lipo -create $slices -output "$joined"
mv -f "$joined" target/apple/libsapiens_core.a
