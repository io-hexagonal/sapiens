#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only

root=$(cd "$(dirname "$0")/.." && pwd)
name_in_a_release=$(sh "$root/scripts/name-of-the-app-in-a-release.sh")
work=$(mktemp -d)
tree="$work/tree"
released="$root/apps/macos/build/release"
trap 'git -C "$root" worktree remove --force "$tree" 2>/dev/null; rm -rf "$work"' EXIT

build_for_release_from_a_tree_of_head() {
    line_naming_the_team=$1
    action=$2
    shift 2
    git -C "$root" worktree add --quiet --detach "$tree" HEAD
    printf '%s\nBUNDLE_ID_PREFIX = %s\n' "$line_naming_the_team" "$bundle_id_prefix" >"$tree/apps/macos/Config/Signing.local.xcconfig"
    (cd "$tree/apps/macos" && xcodegen generate --quiet && xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
        -configuration Release -derivedDataPath "$work/derived" "$@" \
        "SAPIENS_SITE_ADDRESS=$site_address" "$action" >"$work/$action.log" 2>&1) || {
        grep -E "error[: ]" "$work/$action.log" | grep -v "invalid-backup" | tail -20
        echo "error: the Release $action failed." >&2
        exit 1
    }
}

notarise_and_hand_over() {
    signed_app=$1
    codesign --verify --deep --strict "$signed_app"

    ditto -c -k --keepParent "$signed_app" "$work/Sapiens.zip"
    xcrun notarytool submit "$work/Sapiens.zip" --keychain-profile "$notary_profile" --wait
    xcrun stapler staple "$signed_app"
    spctl --assess --type execute --verbose=2 "$signed_app"

    mkdir -p "$released"
    rm -rf "$released/Sapiens.app" "$released/$name_in_a_release"
    ditto "$signed_app" "$released/Sapiens.app"
    ditto -c -k --keepParent "$released/Sapiens.app" "$released/$name_in_a_release"
    echo "Notarised and stapled: $released/$name_in_a_release. Upload it to the release under that name, which the join page downloads."
}
