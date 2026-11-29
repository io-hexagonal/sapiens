#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu

if [ "$#" -ne 5 ]; then
    echo "usage: $0 <address of the published site> <bundle identifier prefix> <team id> <Developer ID signing identity> <notarytool keychain profile>" >&2
    exit 64
fi
site_address=$1
bundle_id_prefix=$2
team=$3
signing_identity=$4
notary_profile=$5

root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
tree="$work/tree"
archive="$work/Sapiens.xcarchive"
released="$root/apps/macos/build/release"
profiles="$HOME/Library/Developer/Xcode/UserData/Provisioning Profiles"
form_of_the_entitlement_outside_the_app_store="content-filter-provider-systemextension"
trap 'git -C "$root" worktree remove --force "$tree" 2>/dev/null; rm -rf "$work"' EXIT

profile_for_direct_distribution_of() {
    for profile in "$profiles"/*.provisionprofile; do
        security cms -D -i "$profile" >"$work/profile.plist" 2>/dev/null || continue
        identifier=$(/usr/libexec/PlistBuddy -c "Print :Entitlements:com.apple.application-identifier" "$work/profile.plist" 2>/dev/null || true)
        reaches_every_mac=$(/usr/libexec/PlistBuddy -c "Print :ProvisionsAllDevices" "$work/profile.plist" 2>/dev/null || true)
        if [ "$identifier" = "$team.$1" ] && [ "$reaches_every_mac" = "true" ]; then
            echo "$profile"
            return 0
        fi
    done
    return 1
}

sign_for_direct_distribution() {
    bundle=$1
    identifier=$2
    codesign -d --entitlements :- "$bundle" 2>/dev/null >"$work/entitlements.plist"
    /usr/libexec/PlistBuddy -c "Set :com.apple.developer.networking.networkextension:0 $form_of_the_entitlement_outside_the_app_store" "$work/entitlements.plist"
    /usr/libexec/PlistBuddy -c "Delete :com.apple.security.get-task-allow" "$work/entitlements.plist" 2>/dev/null || true
    profile=$(profile_for_direct_distribution_of "$identifier") || {
        echo "error: no provisioning profile for direct distribution of $identifier was found for team $team." >&2
        exit 1
    }
    cp "$profile" "$bundle/Contents/embedded.provisionprofile"
    codesign --force --options runtime --timestamp --entitlements "$work/entitlements.plist" --sign "$signing_identity" "$bundle"
}

git -C "$root" worktree add --quiet --detach "$tree" HEAD
printf 'DEVELOPMENT_TEAM = %s\nBUNDLE_ID_PREFIX = %s\n' "$team" "$bundle_id_prefix" >"$tree/apps/macos/Config/Signing.local.xcconfig"

(cd "$tree/apps/macos" && xcodegen generate --quiet && xcodebuild -project Sapiens.xcodeproj -scheme Sapiens \
    -configuration Release -derivedDataPath "$work/derived" -archivePath "$archive" -allowProvisioningUpdates \
    "SAPIENS_SITE_ADDRESS=$site_address" archive >"$work/archive.log" 2>&1) || {
    grep -E "error[: ]" "$work/archive.log" | grep -v "invalid-backup" | tail -20
    echo "error: the Release archive failed." >&2
    exit 1
}

cat >"$work/export.plist" <<EXPORT
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>method</key><string>developer-id</string><key>signingStyle</key><string>automatic</string><key>teamID</key><string>$team</string></dict></plist>
EXPORT
xcodebuild -exportArchive -archivePath "$archive" -exportOptionsPlist "$work/export.plist" -exportPath "$work/asked-for-the-profiles" \
    -allowProvisioningUpdates >"$work/export.log" 2>&1 || true

app="$work/Sapiens.app"
ditto "$archive/Products/Applications/Sapiens.app" "$app"
extension="$app/Contents/Library/SystemExtensions/$bundle_id_prefix.Sapiens.NetworkExtension.systemextension"
sign_for_direct_distribution "$extension" "$bundle_id_prefix.Sapiens.NetworkExtension"
sign_for_direct_distribution "$app" "$bundle_id_prefix.Sapiens"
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
