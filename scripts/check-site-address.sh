#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Refuses a Release build of the macOS app whose SAPIENS_SITE_ADDRESS is not the address of the published site.
# The app writes that address into the mail that carries a report, so a Release build with none, with one that is
# not https, or with one on the Mac that built it, would send every interviewer to a page that is not there.
#
#   sh scripts/check-site-address.sh <configuration> <address>
set -eu
configuration=${1:-}
address=${2:-}

[ "$configuration" = Release ] || exit 0

refuse() {
    echo "error: a Release build needs SAPIENS_SITE_ADDRESS set to the https address of the published site, and it is $1. Build with: xcodebuild … -configuration Release SAPIENS_SITE_ADDRESS=https://<the site>" >&2
    exit 1
}

case "$address" in
    "") refuse "not set" ;;
    https://?*) ;;
    *) refuse "\"$address\", which is not https" ;;
esac

host=${address#https://}
host=${host%%/*}
case "$host" in
    "["*) host=${host%%]*}] ;;
    *) host=${host%%:*} ;;
esac
case "$host" in
    localhost | *.localhost | 127.* | 0.0.0.0 | "[::1]" | "") refuse "\"$address\", which is this Mac's own address" ;;
esac
