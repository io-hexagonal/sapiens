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

views_from_before_the_design_system='AppEvidenceView|DashboardView|DevicesView|LiveView|MenuBarView|NetworkView|OverviewView|PrivacyView|SettingsView|TimelineListView'
classes_that_read_the_mac_or_write_files='ActivityStore|NetworkCollector|Permissions|MediaDeviceCollector|IdleMonitor|MacEnvironment|FocusResolver|ReportFiles|NetworkExtensionSetup|SystemSettingsPanes|AppLocation'
step "App: views name nothing that reads the Mac or writes files"
naming=$(grep -rnowE "(NS[A-Z][A-Za-z0-9_]*|AX[A-Z][A-Za-z0-9_]*|CG[A-Z][A-Za-z0-9_]*|$classes_that_read_the_mac_or_write_files)" \
        apps/macos/Sapiens/UI --include='*.swift' \
    | grep -vE ':(CGFloat|CGSize|CGPoint|CGRect)$' \
    | grep -vE '^apps/macos/Sapiens/UI/CompanyLogo\.swift:[0-9]+:NSImage$' \
    | grep -vE "^apps/macos/Sapiens/UI/($views_from_before_the_design_system)\.swift:" || true)
if [ -n "$naming" ]; then
    echo "$naming"
    echo "error: a view in apps/macos/Sapiens/UI names an AppKit, Accessibility or Core Graphics type, or a class that reads the Mac or writes files." >&2
    exit 1
fi

step "App: wording imports Foundation only"
importing=$(grep -rnE '^[[:space:]]*import[[:space:]]+' apps/macos/Sapiens/Wording --include='*.swift' \
    | grep -vE 'import[[:space:]]+Foundation[[:space:]]*$' || true)
if [ -n "$importing" ]; then
    echo "$importing"
    echo "error: files in apps/macos/Sapiens/Wording may import Foundation only." >&2
    exit 1
fi

step "App: colours, fonts and corners come from the design system"
untokened=$(grep -rnE 'Color\(red:|\.(red|green|accentColor)([^A-Za-z0-9_]|$)|\.font\(\.system\(|cornerRadius:[[:space:]]*[0-9]' \
        apps/macos/Sapiens/UI --include='*.swift' \
    | grep -v '^apps/macos/Sapiens/UI/Design/' \
    | grep -vE "^apps/macos/Sapiens/UI/($views_from_before_the_design_system)\.swift:" || true)
if [ -n "$untokened" ]; then
    echo "$untokened"
    echo "error: outside apps/macos/Sapiens/UI/Design, a view takes its colours, fonts and corners from the design system." >&2
    exit 1
fi

step "App: the one check of the system's version is the glass"
checking=$(grep -rn '#available(macOS 26' apps/macos/Sapiens --include='*.swift' \
    | grep -v '^apps/macos/Sapiens/UI/Design/WindowGlass.swift:' || true)
if [ -n "$checking" ]; then
    echo "$checking"
    echo "error: only apps/macos/Sapiens/UI/Design/WindowGlass.swift may ask whether it runs on macOS 26." >&2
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
