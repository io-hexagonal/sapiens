// SPDX-License-Identifier: AGPL-3.0-only
export const PNG_OF_ONE_PIXEL = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";
export const WEBP_OF_ONE_PIXEL = "UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==";
export const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

export function pngOfByteCount(count) {
  const bytes = new Uint8Array(count);
  bytes.set(PNG_SIGNATURE);
  return `data:image/png;base64,${Buffer.from(bytes).toString("base64")}`;
}
