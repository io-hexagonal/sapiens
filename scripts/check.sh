#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Runs every check this project has, in the order that fails fastest. Exits at the first failure.
#
#   sh scripts/check.sh          everything
#   sh scripts/check.sh core     the Rust core only (works on any system with Rust)
set -eu
cd "$(dirname "$0")/.."
PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

step() { printf '\n== %s\n' "$1"; }

step "Core: formatting"
(cargo fmt --all --check)

step "Core: lints"
(cargo clippy --workspace --all-targets --locked -- -D warnings)

# The app links the optimised build, so the tests run against that one too.
step "Core: tests"
(cargo test --workspace --locked --quiet)
step "Core: tests, optimised build"
(cargo test --workspace --locked --quiet --release)

if command -v zoner >/dev/null 2>&1; then
    step "Core: zoner"
    (zoner check --format agent)
else
    step "Core: zoner (skipped: not installed)"
fi

[ "${1:-all}" = core ] && { printf '\nCore checks passed.\n'; exit 0; }

if command -v node >/dev/null 2>&1; then
    step "Site: tests"
    (cd site && node --test)
else
    step "Site: tests (skipped: node is not installed)"
fi

# The user interface shows what it is given. Reading the machine belongs to the adapters,
# so a view may bring in the interface frameworks and nothing else.
step "App: the user interface imports interface frameworks only"
reaching=$(grep -rnE '(^|[[:space:]])import[[:space:]]+[A-Za-z_]' apps/macos/Sapiens/UI --include='*.swift' \
    | grep -vE 'import[[:space:]]+(SwiftUI|Charts|AVKit)[[:space:]]*$' || true)
if [ -n "$reaching" ]; then
    echo "$reaching"
    echo "error: files in apps/macos/Sapiens/UI may import SwiftUI, Charts and AVKit only." >&2
    exit 1
fi

step "App: build and tests"
log=$(mktemp)
trap 'rm -f "$log"' EXIT
if ! (cd apps/macos && xcodegen generate --quiet && xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
        -derivedDataPath build -allowProvisioningUpdates test) >"$log" 2>&1; then
    grep -E "error[: ]|failed|FAILED" "$log" | grep -v "DVTProvisioningProfileManager" | tail -30
    echo "error: the app did not build or its tests failed." >&2
    exit 1
fi
grep -E "Executed [0-9]+ tests" "$log" | tail -1

printf '\nAll checks passed.\n'
