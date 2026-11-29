// SPDX-License-Identifier: AGPL-3.0-only
export function textOfUtf8(bytes) {
  if (bytes === null) {
    return null;
  }
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
}
