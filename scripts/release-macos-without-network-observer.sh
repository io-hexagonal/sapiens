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

. "$(dirname "$0")/parts-of-a-macos-release.sh"
app="$work/Sapiens.app"

build_for_release_from_a_tree_of_head "DEVELOPMENT_TEAM =" build CODE_SIGNING_ALLOWED=NO

ditto "$work/derived/Build/Products/Release/Sapiens.app" "$app"
rm -rf "$app/Contents/Library/SystemExtensions"
rmdir "$app/Contents/Library" 2>/dev/null || true

codesign --force --options runtime --timestamp --sign "$signing_identity" "$app"
notarise_and_hand_over "$app"
