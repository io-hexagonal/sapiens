#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
set -eu
cd "$(dirname "$0")/.."
sealer=$(mktemp -d)
trap 'rm -rf "$sealer"' EXIT
swiftc -o "$sealer/seal" scripts/seal-with-the-app/main.swift apps/macos/Sapiens/Sealing/*.swift \
    apps/macos/Sapiens/Support/Data+Base64url.swift apps/macos/Sapiens/Core/CoreTypes.swift
"$sealer/seal" "$@"
