#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu

name=$(sed -nE 's/^export const NAME_OF_THE_APP_IN_A_RELEASE = "([A-Za-z0-9._-]+\.zip)";$/\1/p' "$(dirname "$0")/../site/assets/repository.js")
if [ -z "$name" ]; then
    echo "error: site/assets/repository.js names no file ending in .zip as NAME_OF_THE_APP_IN_A_RELEASE, which the join page downloads and a release has to carry." >&2
    exit 1
fi
printf '%s\n' "$name"
