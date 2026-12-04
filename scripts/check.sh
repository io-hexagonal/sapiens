#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
. scripts/look-where-rust-and-homebrew-are-installed.sh

step() { printf '\n== %s\n' "$1"; }

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    step "Comments: the licence line, what a tool requires, and nothing else"
    sh scripts/try-the-comment-check.sh "$scratch/comments"
    if ! git ls-files --cached --others --exclude-standard \
            | grep -vE '^(\.claude|\.zoner|notes)/|^site/assets/(service|platform)-marks/' \
            | while IFS= read -r path; do [ -f "$path" ] && printf '%s\n' "$path"; done \
            | tr '\n' '\0' | xargs -0 sh scripts/check-comments.sh; then
        echo "error: a file carries a comment that is not the licence line or what a tool requires, or has no licence line where it belongs. docs/conventions.md says which comments there are." >&2
        exit 1
    fi
else
    step "Comments (skipped: this is not a git checkout, so the files to read are not known)"
fi

step "Core: formatting"
(cargo fmt --all --check)

step "Core: lints"
(cargo clippy --workspace --all-targets --locked -- -D warnings)

if rustup target list --installed 2>/dev/null | grep -q '^x86_64-pc-windows-msvc$'; then
    step "Core: lints of the Windows adapters and host, built for Windows"
    (cargo clippy -p adapter-windows -p sapiens-windows --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings)
else
    step "Core: lints of the Windows adapters and host, built for Windows (skipped: run rustup target add x86_64-pc-windows-msvc)"
fi

step "Core: tests"
(cargo test --workspace --locked --quiet)
step "Core: tests, optimised build"
(cargo test --workspace --locked --quiet --release)

words_never_said=$(sed -n 's/^ *"\([^"]*\)",\{0,1\}$/\1/p' core/fixtures/wording/words-never-said.json | paste -sd '|' -)
if [ -z "$words_never_said" ]; then
    echo "error: core/fixtures/wording/words-never-said.json lists no word, one to a line, as this check reads it." >&2
    exit 1
fi

step "Core and Windows host: what they say uses the product's words"
banned=$(grep -rnoE '"([^"\\]|\\.)*"' core/crates/sapiens-domain/src apps/windows/src --include='*.rs' \
    | grep -iE "$words_never_said" || true)
if [ -n "$banned" ]; then
    echo "$banned"
    echo "error: the core and the Windows host never say any of: $(printf '%s' "$words_never_said" | sed 's/|/, /g')." >&2
    exit 1
fi

step "Core: the thresholds the documents state are the ones the rules hold"
sh scripts/check-thresholds-page.sh

step "Core: the limits the formats page states are the ones the code holds"
sh scripts/check-formats-page.sh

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

step "Site and release: the release script names the app as the join page downloads it"
sh scripts/name-of-the-app-in-a-release.sh >/dev/null

step "Site and docs: the oldest macOS they name is the one the app is built for"
oldest_macos=$(sed -nE 's/^    macOS: "([0-9]+(\.[0-9]+)*)"$/\1/p' apps/macos/project.yml | sed -E 's/\.0$//')
if [ -z "$oldest_macos" ]; then
    echo "error: apps/macos/project.yml gives no deployment target for macOS that this check can read." >&2
    exit 1
fi
for place in "site/join/index.html:Sapiens runs on a Mac with macOS $oldest_macos or later." \
        "site/details/index.html:The app works on macOS $oldest_macos and later." \
        "docs/building.md:- macOS $oldest_macos or later, and Xcode" \
        "docs/limitations.md:| macOS $oldest_macos and later |"; do
    if ! grep -qF -- "${place#*:}" "${place%%:*}"; then
        echo "error: ${place%%:*} does not say \"${place#*:}\", and the app is built for macOS $oldest_macos and later (apps/macos/project.yml)." >&2
        exit 1
    fi
done

step "App: the user interface imports SwiftUI only"
reaching=$(grep -rnE '(^|[[:space:]])import[[:space:]]+[A-Za-z_]' apps/macos/Sapiens/UI --include='*.swift' \
    | grep -vE 'import[[:space:]]+SwiftUI[[:space:]]*$' || true)
if [ -n "$reaching" ]; then
    echo "$reaching"
    echo "error: files in apps/macos/Sapiens/UI may import SwiftUI only." >&2
    exit 1
fi

step "App: views name nothing that reads the Mac or writes files"
types_that_read_the_mac_or_write_files=$(grep -rhoE '^(final class|class|struct|enum|protocol|actor) [A-Z][A-Za-z0-9_]*' \
        apps/macos/Sapiens/System apps/macos/Sapiens/Storage apps/macos/Sapiens/Observing/Collectors --include='*.swift' \
    | awk '{ print $NF }' | sort -u | paste -sd '|' -)
naming=$(grep -rnowE "(NS[A-Z][A-Za-z0-9_]*|AX[A-Z][A-Za-z0-9_]*|CG[A-Z][A-Za-z0-9_]*|$types_that_read_the_mac_or_write_files)" \
        apps/macos/Sapiens/UI --include='*.swift' \
    | grep -vE ':(CGFloat|CGSize|CGPoint|CGRect)$' \
    | grep -vE '^apps/macos/Sapiens/UI/CompanyLogo\.swift:[0-9]+:NSImage$' || true)
if [ -n "$naming" ]; then
    echo "$naming"
    echo "error: a view in apps/macos/Sapiens/UI names an AppKit, Accessibility or Core Graphics type, or a type from System/, Storage/ or Observing/Collectors/." >&2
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

step "App: wording names nothing that reads the Mac or writes files"
naming=$(grep -rnowE "($types_that_read_the_mac_or_write_files)" apps/macos/Sapiens/Wording --include='*.swift' || true)
if [ -n "$naming" ]; then
    echo "$naming"
    echo "error: a file in apps/macos/Sapiens/Wording names a type from System/, Storage/ or Observing/Collectors/." >&2
    exit 1
fi

lines_outside_debug_that_match() {
    pattern=$1
    shift
    find "$@" -name '*.swift' -exec awk -v pattern="$pattern" '
        FNR == 1 { depth = 0 }
        /^[[:space:]]*#if[[:space:]]/ { depth += 1; isDebug[depth] = ($2 == "DEBUG"); next }
        /^[[:space:]]*#(elseif|else)([[:space:]]|$)/ { isDebug[depth] = 0; next }
        /^[[:space:]]*#endif/ { depth -= 1; next }
        $0 ~ pattern {
            isInsideDebug = 0
            for (level = 1; level <= depth; level += 1) if (isDebug[level]) isInsideDebug = 1
            if (!isInsideDebug) print FILENAME ":" FNR ":" $0
        }' {} + || true
}

step "App: views and wording reach no finding, which the candidate never sees"
types_that_hold_findings='SessionReport|AppReport|ReportedAiFinding|AiFinding|AiFindingLevel|EvidenceThisSecond|AppEvidence|CameraAndMicrophone|CameraAndMicrophoneFinding|CameraAndMicrophoneLevel|SoftwareDevices|ConcludedSession|FinishedReport|SessionState'
members_that_reach_findings='finding|cameraAndMicrophone|finished|evidenceThisSecond|reportAsTheCoreWroteIt'
reaching=$(lines_outside_debug_that_match \
    "(^|[^A-Za-z0-9_])($types_that_hold_findings)([^A-Za-z0-9_]|$)|[.]($members_that_reach_findings)([^A-Za-z0-9_]|$)" \
    apps/macos/Sapiens/UI apps/macos/Sapiens/Wording)
if [ -n "$reaching" ]; then
    echo "$reaching"
    echo "error: outside #if DEBUG, a file in apps/macos/Sapiens/UI or apps/macos/Sapiens/Wording names the full report, a finding, the camera and microphone part or the session state that holds them. A view is given ReportTheCandidateSees, because the candidate never sees a finding." >&2
    exit 1
fi

step "App: what only a Debug build holds is used only inside #if DEBUG"
types_only_a_debug_build_holds=$(sed -nE 's/^(struct|enum) ([A-Za-z]+)[:<].*/\2/p' apps/macos/Sapiens/Core/CoreTypes+FullReport.swift | paste -sd '|' -)
if [ -z "$types_only_a_debug_build_holds" ]; then
    echo "error: apps/macos/Sapiens/Core/CoreTypes+FullReport.swift declares no type this check can read, so it cannot tell what a Release build lacks." >&2
    exit 1
fi
members_only_a_debug_build_holds='observe|learn|reportInFull'
undebugged=$(lines_outside_debug_that_match \
    "(^|[^A-Za-z0-9_])($types_only_a_debug_build_holds)([^A-Za-z0-9_]|$)|[.]($members_only_a_debug_build_holds)[(]|[(]json:" \
    apps/macos/Sapiens | grep -v '^apps/macos/Sapiens/Preview Content/' || true)
if [ -n "$undebugged" ]; then
    echo "$undebugged"
    echo "error: outside #if DEBUG and Preview Content, a file names a type of Core/CoreTypes+FullReport.swift or a call CoreSession holds for Debug builds only, so a Release build would not compile." >&2
    exit 1
fi

step "App: colours, fonts and corners come from the design system"
untokened=$(grep -rnE 'Color\(red:|\.(red|green|accentColor)([^A-Za-z0-9_]|$)|\.font\(\.system\(|cornerRadius:[[:space:]]*[0-9]' \
        apps/macos/Sapiens/UI --include='*.swift' \
    | grep -v '^apps/macos/Sapiens/UI/Design/' || true)
if [ -n "$untokened" ]; then
    echo "$untokened"
    echo "error: outside apps/macos/Sapiens/UI/Design, a view takes its colours, fonts and corners from the design system." >&2
    exit 1
fi

step "App: what the app says uses the product's words"
words_the_app_never_says="$words_never_said|clock|score"
banned=$(grep -rnoE '"([^"\\]|\\.)*"' apps/macos/Sapiens/App apps/macos/Sapiens/UI apps/macos/Sapiens/Wording --include='*.swift' \
    | grep -iE "$words_the_app_never_says" || true)
if [ -n "$banned" ]; then
    echo "$banned"
    echo "error: the app says invitation, session, getting ready, rehearsal, finding and not covered; it never says any of: $(printf '%s' "$words_the_app_never_says" | sed 's/|/, /g')." >&2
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

step "App: reading a report as the interviewer, and rehearsing, are built for debugging only"
names_of_the_development_mode='ReportPageLink|readAsTheInterviewer|DevelopmentBuildAction|Read it as the interviewer|Development build|beginRehearsal|Rehearse alone|Rehearse again'
undebugged=$(lines_outside_debug_that_match "$names_of_the_development_mode" apps/macos/Sapiens)
if [ -n "$undebugged" ]; then
    echo "$undebugged"
    echo "error: the development mode (reading a report as the interviewer, and rehearsing) belongs inside #if DEBUG, so that a Release build does not contain it." >&2
    exit 1
fi

step "App: a Release build is refused without the address of the published site"
for address in "" "http://127.0.0.1:8765" "http://sapiens.example" "https://localhost" "https://localhost:8765/sapiens" \
        "https://127.0.0.1:8765" "https://[::1]:8765" "https://dev.localhost/sapiens" "https://" "https://0.0.0.0"; do
    if sh scripts/check-site-address.sh Release "$address" 2>/dev/null; then
        echo "error: scripts/check-site-address.sh accepted \"$address\" for a Release build." >&2
        exit 1
    fi
done
for address in "https://sapiens.example" "https://example.github.io/sapiens" "https://sapiens.example:8443/"; do
    if ! sh scripts/check-site-address.sh Release "$address"; then
        echo "error: scripts/check-site-address.sh refused \"$address\" for a Release build." >&2
        exit 1
    fi
done
if ! sh scripts/check-site-address.sh Debug "http://127.0.0.1:8765" || ! sh scripts/check-site-address.sh Debug ""; then
    echo "error: scripts/check-site-address.sh refused a Debug build, which may use the site served on this Mac." >&2
    exit 1
fi
if ! awk '/^ {0,5}[^ ]/ { inConfigs = 0; inDebug = 0 } /^      configs:/ { inConfigs = 1 } inConfigs && /^        [A-Za-z]+:/ { inDebug = /Debug:/ }
        /^[[:space:]]*SAPIENS_SITE_ADDRESS:/ && !inDebug { found = 1 } END { exit found }' apps/macos/project.yml; then
    echo "error: apps/macos/project.yml gives SAPIENS_SITE_ADDRESS a value outside the Debug configuration, so a Release build would have a default." >&2
    exit 1
fi

log="$scratch/log"

if command -v node >/dev/null 2>&1; then
    step "App and site: the site opens the report the app seals"
    (sh scripts/seal-with-the-app.sh | node scripts/open-what-the-app-sealed.mjs)
    step "Windows host and site: the site opens the report the Windows host seals"
    (cargo run --quiet --locked -p sapiens-windows --example seal_the_example_report | node scripts/open-what-the-app-sealed.mjs)
else
    step "App and site: the site opens the report the app seals (skipped: node is not installed)"
fi

step "App: build and tests"
if ! (cd apps/macos && xcodegen generate --quiet && xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
        -derivedDataPath build -allowProvisioningUpdates test) >"$log" 2>&1; then
    grep -E "error[: ]|failed|FAILED" "$log" | grep -v "DVTProvisioningProfileManager" | tail -30
    echo "error: the app did not build or its tests failed." >&2
    exit 1
fi
grep -E "^Test Suite '[A-Za-z]+\.xctest' (passed|failed)|^[[:space:]]*Executed [0-9]+ tests" "$log" \
    | awk '/\.xctest/ { bundle = $3; next } bundle != "" { gsub(/^[[:space:]]+/, ""); print bundle ": " $0; bundle = "" }'

printf '\nAll checks passed.\n'
