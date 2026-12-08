#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/scripts/look-where-rust-and-homebrew-are-installed.sh"
settings="$root/apps/macos/Config/Release.local"
step=${1:-build}

if [ "$#" -gt 1 ] || { [ "$step" != build ] && [ "$step" != publish ]; }; then
    echo "usage: $0 [build|publish]" >&2
    exit 64
fi

setting() {
    value=$(sed -nE "s/^$1 = (.+)$/\1/p" "$settings" 2>/dev/null || true)
    if [ -z "$value" ]; then
        echo "error: $settings has no line \"$1 = …\". docs/building.md lists the five lines a release reads from it." >&2
        exit 1
    fi
    printf '%s\n' "$value"
}

site_address=$(setting SITE_ADDRESS)
bundle_id_prefix=$(setting BUNDLE_ID_PREFIX)
team=$(setting TEAM)
signing_identity=$(setting SIGNING_IDENTITY)
notary_profile=$(setting NOTARY_PROFILE)

name_in_a_release=$(sh "$root/scripts/name-of-the-app-in-a-release.sh")
released="$root/apps/macos/build/release"
version=$(sed -nE 's/^        MARKETING_VERSION: "([0-9.]+)"$/\1/p' "$root/apps/macos/project.yml" | head -1)
tag="v$version"
commit=$(git -C "$root" rev-parse --short HEAD)

if [ "$step" = publish ]; then
    if [ -n "$(git -C "$root" status --porcelain --untracked-files=no)" ]; then
        echo "error: there are changes that are not committed, and a release is built from HEAD. Commit them or put them aside first." >&2
        exit 1
    fi
    git -C "$root" fetch --quiet origin main
    if ! git -C "$root" merge-base --is-ancestor HEAD origin/main; then
        echo "error: $commit is not on origin/main, so the release would be of code the repository does not show. Merge and push it first." >&2
        exit 1
    fi
    if gh release view "$tag" >/dev/null 2>&1; then
        echo "error: $tag is already released. Raise MARKETING_VERSION for both targets in apps/macos/project.yml, commit, and run this again." >&2
        exit 1
    fi
fi

sh "$root/scripts/release-macos.sh" "$site_address" "$bundle_id_prefix" "$team" "$signing_identity" "$notary_profile"

build=$(/usr/libexec/PlistBuddy -c "Print :CFBundleVersion" "$released/Sapiens.app/Contents/Info.plist")
printf '\nSapiens %s (build %s) from %s: %s\n' "$version" "$build" "$commit" "$released/$name_in_a_release"
printf 'sha256 %s\n' "$(shasum -a 256 "$released/$name_in_a_release" | cut -d' ' -f1)"

if [ "$step" = build ]; then
    echo "Not published. \"sh scripts/release.sh publish\" builds it again from HEAD and releases it as $tag."
    exit 0
fi

oldest_macos=$(sed -nE 's/^    macOS: "([0-9]+)(\.[0-9]+)*"$/\1/p' "$root/apps/macos/project.yml")
gh release create "$tag" "$released/$name_in_a_release" --target "$(git -C "$root" rev-parse HEAD)" --title "Sapiens $version for Mac" \
    --notes "Sapiens for Mac, version $version (build $build), signed with a Developer ID and notarised by Apple. Download $name_in_a_release, unzip it and move Sapiens to your Applications folder. Requires macOS $oldest_macos or later. Built from $commit."

download=$(cd "$root/site" && node --input-type=module -e 'import { downloadAddressOfTheApp } from "./assets/repository.js"; console.log(downloadAddressOfTheApp(new URL(process.argv[1])));' "$site_address")
answer=$(curl -sIL -o /dev/null -w '%{http_code}' "$download")
if [ "$answer" != 200 ]; then
    echo "error: $tag is released, but $download, which the join page leads to, answers $answer to someone who is not signed in. A private repository answers 404." >&2
    exit 1
fi
echo "Released as $tag. The join page's download answers: $download"
