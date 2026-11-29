#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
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
