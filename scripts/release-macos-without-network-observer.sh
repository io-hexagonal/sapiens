#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu

if [ "$#" -ne 4 ]; then
    echo "usage: $0 <address of the published site> <bundle identifier prefix> <Developer ID signing identity> <notarytool keychain profile>" >&2
    exit 64
fi
site_address=$1
bundle_id_prefix=$2
signing_identity=$3
notary_profile=$4

root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
tree="$work/tree"
released="$root/apps/macos/build/release"
app="$work/Sapiens.app"
trap 'git -C "$root" worktree remove --force "$tree" 2>/dev/null; rm -rf "$work"' EXIT

git -C "$root" worktree add --quiet --detach "$tree" HEAD
printf 'DEVELOPMENT_TEAM =\nBUNDLE_ID_PREFIX = %s\n' "$bundle_id_prefix" >"$tree/apps/macos/Config/Signing.local.xcconfig"

(cd "$tree/apps/macos" && xcodegen generate --quiet && xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
    -configuration Release -derivedDataPath "$work/derived" CODE_SIGNING_ALLOWED=NO \
    "SAPIENS_SITE_ADDRESS=$site_address" build >"$work/build.log" 2>&1) || {
    grep -E "error[: ]" "$work/build.log" | tail -20
    echo "error: the Release build failed." >&2
    exit 1
}

ditto "$work/derived/Build/Products/Release/Sapiens.app" "$app"
rm -rf "$app/Contents/Library/SystemExtensions"
rmdir "$app/Contents/Library" 2>/dev/null || true

codesign --force --options runtime --timestamp --sign "$signing_identity" "$app"
codesign --verify --deep --strict "$app"

ditto -c -k --keepParent "$app" "$work/Sapiens.zip"
xcrun notarytool submit "$work/Sapiens.zip" --keychain-profile "$notary_profile" --wait
xcrun stapler staple "$app"
spctl --assess --type execute --verbose=2 "$app"

mkdir -p "$released"
rm -rf "$released/Sapiens.app" "$released/Sapiens.zip"
ditto "$app" "$released/Sapiens.app"
ditto -c -k --keepParent "$released/Sapiens.app" "$released/Sapiens.zip"
echo "Notarised and stapled: $released/Sapiens.zip"
