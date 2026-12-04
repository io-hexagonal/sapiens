#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
page=docs/formats.md
domain=core/crates/sapiens-domain/src
site=site/assets
BASE64URL_CHARACTERS_PER_GROUP=4
BYTES_PER_GROUP=3
failed=0

limit_of_the_core() {
    value=$(sed -n "s/^\(pub\((crate)\)\{0,1\} \)\{0,1\}const $2: [a-z0-9]* = \([0-9_]*\);\$/\3/p" "$domain/$1.rs" | tr -d _)
    if [ -z "$value" ]; then
        echo "error: $domain/$1.rs no longer holds the limit $2, which $page states." >&2
        exit 1
    fi
    printf '%s' "$value"
}

limit_of_the_site() {
    value=$(sed -n "s/^\(export \)\{0,1\}const $2 = \([0-9_]*\);\$/\2/p" "$site/$1.js" | tr -d _)
    if [ -z "$value" ]; then
        echo "error: $site/$1.js no longer holds the limit $2, which $page states." >&2
        exit 1
    fi
    printf '%s' "$value"
}

letters_of_the_marker() {
    marker=$(sed -n 's/^export const MARKER_OF_A_SEALED_REPORT = "\([A-Z]*\)";$/\1/p' "$site/sealed-report-marker.js")
    if [ -z "$marker" ]; then
        echo "error: $site/sealed-report-marker.js no longer holds the marker of a sealed report, which $page counts." >&2
        exit 1
    fi
    printf '%s' "${#marker}"
}

with_thousands_apart() {
    printf '%s' "$1" | awk '{ text = $0; while (text ~ /[0-9][0-9][0-9][0-9]($|,)/) sub(/[0-9][0-9][0-9]($|,)/, ",&", text); print text }'
}

page_says() {
    if ! grep -qF -- "$1" "$page"; then
        echo "error: $page does not say \"$1\", which is what the code holds." >&2
        failed=1
    fi
}

another_page_says() {
    if ! grep -qF -- "$2" "$1"; then
        echo "error: $1 does not say \"$2\", which is what the code holds." >&2
        failed=1
    fi
}

if [ "$(with_thousands_apart 768)" != 768 ] || [ "$(with_thousands_apart 8192)" != 8,192 ] || [ "$(with_thousands_apart 4194304)" != 4,194,304 ]; then
    echo "error: this check does not write a number as the page writes it, with its thousands apart." >&2
    exit 1
fi

most_characters_shown=$(limit_of_the_core invitation MOST_CHARACTERS_SHOWN)
fewest_minutes=$(limit_of_the_core invitation FEWEST_MINUTES)
most_minutes=$(limit_of_the_core invitation MOST_MINUTES)
most_characters_of_an_email_address=$(limit_of_the_core email_address MOST_CHARACTERS)
most_logo_bytes=$(limit_of_the_core logo MOST_LOGO_BYTES)
most_icon_bytes=$(limit_of_the_core icon MOST_ICON_BYTES)
most_characters_of_what_the_writer_says=$(limit_of_the_core report_writer MOST_CHARACTERS)
bytes_of_an_invitation_id=$(limit_of_the_core invitation BYTE_COUNT_OF_AN_INVITATION_ID)
bytes_of_a_report_key=$(limit_of_the_core report_key BYTE_COUNT_OF_AN_UNCOMPRESSED_POINT)
version_of_the_seal=$(limit_of_the_site sealed-report VERSION_OF_THE_SEAL)
bytes_of_the_version=$(limit_of_the_site sealed-report BYTE_COUNT_OF_THE_VERSION)
bytes_of_the_tag=$(limit_of_the_site sealed-report BYTE_COUNT_OF_THE_TAG)
bytes_of_a_bucket=$(limit_of_the_site sealed-report BYTE_COUNT_OF_A_BUCKET)
most_bytes_unpacked=$(limit_of_the_site sealed-report MOST_BYTES_OF_AN_UNPACKED_REPORT)

bytes_of_the_clear_part=$(($(letters_of_the_marker) + bytes_of_the_version + bytes_of_an_invitation_id + bytes_of_a_report_key))
bytes_beside_the_buckets=$((bytes_of_the_clear_part + bytes_of_the_tag))
fewest_bytes_sealed=$((bytes_beside_the_buckets + bytes_of_a_bucket))
fewest_characters_as_base64url=$(((fewest_bytes_sealed * BASE64URL_CHARACTERS_PER_GROUP + BYTES_PER_GROUP - 1) / BYTES_PER_GROUP))

page_says "Each 1 to $most_characters_shown characters."
page_says "How long the session may run. $fewest_minutes to $most_minutes."
page_says "at most $most_characters_of_an_email_address characters, with exactly one"
page_says "holds more than $(with_thousands_apart "$most_logo_bytes") bytes of image, counted after decoding;"
page_says "one at the limit of $(with_thousands_apart "$most_logo_bytes") bytes"
page_says "holds more than $(with_thousands_apart "$most_icon_bytes") bytes of image, counted after decoding;"
page_says "Each is 1 to $most_characters_of_what_the_writer_says characters"
page_says "to a whole number of buckets of $(with_thousands_apart "$bytes_of_a_bucket") bytes"
page_says "$bytes_beside_the_buckets more than a whole number of buckets, so at least $(with_thousands_apart "$fewest_bytes_sealed"):"
page_says "| $bytes_of_the_clear_part | n | The padded report, encrypted. n is a multiple of $(with_thousands_apart "$bytes_of_a_bucket"). |"
page_says "| 0 to $(with_thousands_apart "$((bytes_of_a_bucket - 1))") | Bytes of zero, as many as bring the whole to the next multiple of $(with_thousands_apart "$bytes_of_a_bucket")"
page_says "The version of the seal: \`0$version_of_the_seal\`."
page_says "to no more than $(with_thousands_apart "$most_bytes_unpacked") bytes"
page_says "A sealed report is at least $(with_thousands_apart "$fewest_bytes_sealed") bytes, which is $(with_thousands_apart "$fewest_characters_as_base64url") characters as base64url"
another_page_says docs/limitations.md "padded to a whole number of buckets of $(with_thousands_apart "$bytes_of_a_bucket") bytes"
another_page_says docs/limitations.md "a report that outgrows one bucket is $(with_thousands_apart "$bytes_of_a_bucket") bytes longer"

ancestors_the_mac_reads=$(sed -n 's/^    static let mostAncestorsSearchedForALauncher = \([0-9]*\)$/\1/p' apps/macos/Sapiens/System/LauncherSearch.swift)
ancestors_windows_reads=$(sed -n 's/^const MOST_ANCESTORS_SEARCHED_FOR_A_LAUNCHER: usize = \([0-9]*\);$/\1/p' core/crates/adapter-windows/src/launcher.rs)
if [ -z "$ancestors_the_mac_reads" ] || [ -z "$ancestors_windows_reads" ]; then
    echo "error: apps/macos/Sapiens/System/LauncherSearch.swift or core/crates/adapter-windows/src/launcher.rs no longer holds how many ancestors the search for a launcher reads, which docs/architecture.md states." >&2
    exit 1
fi
if [ "$ancestors_the_mac_reads" != "$ancestors_windows_reads" ]; then
    echo "error: the Mac reads $ancestors_the_mac_reads ancestors in search of a launcher and Windows $ancestors_windows_reads; docs/architecture.md says every host reads as many, so that the same behaviour gives the same family." >&2
    failed=1
fi
another_page_says docs/architecture.md "A host looks at most $ancestors_windows_reads ancestors up."

crates_the_windows_host_seals_with=$(sed -n '/^fn reviewed_third_party_crates_for/,/^}/s/^ *"sapiens-windows" => &\[\("[a-z0-9_", -]*"\)\],$/\1/p' core/crates/sapiens-core/tests/architecture.rs | tr -d '",')
if [ -z "$crates_the_windows_host_seals_with" ]; then
    echo "error: core/crates/sapiens-core/tests/architecture.rs no longer lists the crates sapiens-windows may use, which $page names." >&2
    exit 1
fi
for crate in $crates_the_windows_host_seals_with; do
    page_says "\`$crate\`"
done
if [ "$(printf '%s\n' $crates_the_windows_host_seals_with | wc -l | tr -d ' ')" != 5 ]; then
    echo "error: docs/conventions.md says sapiens-windows uses the five crates it seals with, and the architecture test lists another number." >&2
    failed=1
fi
another_page_says docs/conventions.md "\`sapiens-windows\` uses the five crates it seals with"

exit "$failed"
