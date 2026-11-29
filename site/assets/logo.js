// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes, bytesToBase64url } from "./base64url.js";

export const MOST_LOGO_BYTES = 768;
export const SIDES_TO_TRY_IN_PIXELS = [56, 48, 40, 32];
export const WEBP_QUALITIES_TO_TRY = [0.9, 0.8, 0.7, 0.6, 0.5];

const DATA_URL_START = "data:";
const BASE64_MARKER = ";base64,";
const SYMBOLS_PER_GROUP = 4;
const STANDARD_BASE64 = /^[A-Za-z0-9+/]*(?:={1,2})?$/;
const SIGNATURE_OF_MEDIA_TYPE = {
  "image/png": (bytes) => startsWith(bytes, [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
  "image/webp": (bytes) => startsWith(bytes, [0x52, 0x49, 0x46, 0x46]) && startsWith(bytes.subarray(8), [0x57, 0x45, 0x42, 0x50]),
};

export function logoDataUrl() {
  return (value, path) =>
    problemWithLogo(value) === null
      ? []
      : [`${path} must be a PNG or WebP image of at most ${MOST_LOGO_BYTES} bytes, written as a data: URL in base64.`];
}

export function problemWithLogo(value) {
  if (typeof value !== "string" || !value.startsWith(DATA_URL_START) || !value.includes(BASE64_MARKER)) {
    return "notADataUrl";
  }
  const markerAt = value.indexOf(BASE64_MARKER);
  const mediaType = value.slice(DATA_URL_START.length, markerAt);
  if (!Object.hasOwn(SIGNATURE_OF_MEDIA_TYPE, mediaType)) {
    return "mediaType";
  }
  const bytes = standardBase64ToBytes(value.slice(markerAt + BASE64_MARKER.length));
  if (bytes === null) {
    return "base64";
  }
  if (bytes.length > MOST_LOGO_BYTES) {
    return "tooLarge";
  }
  return SIGNATURE_OF_MEDIA_TYPE[mediaType](bytes) ? null : "notTheImageItNames";
}

export function encodingsToTry() {
  return SIDES_TO_TRY_IN_PIXELS.flatMap((side) => [
    ...WEBP_QUALITIES_TO_TRY.map((quality) => ({ side, mediaType: "image/webp", quality })),
    { side, mediaType: "image/png", quality: undefined },
  ]);
}

export function pngDataUrlOf(bytes) {
  return `${DATA_URL_START}image/png${BASE64_MARKER}${bytesToStandardBase64(bytes)}`;
}

export function squareInTheMiddle(width, height) {
  const side = Math.min(width, height);
  return { x: (width - side) / 2, y: (height - side) / 2, side };
}

function standardBase64ToBytes(encoded) {
  if (encoded.length % SYMBOLS_PER_GROUP !== 0 || !STANDARD_BASE64.test(encoded)) {
    return null;
  }
  return base64urlToBytes(encoded.replace(/=+$/, "").replaceAll("+", "-").replaceAll("/", "_"));
}

function bytesToStandardBase64(bytes) {
  const encoded = bytesToBase64url(bytes).replaceAll("-", "+").replaceAll("_", "/");
  return encoded.padEnd(Math.ceil(encoded.length / SYMBOLS_PER_GROUP) * SYMBOLS_PER_GROUP, "=");
}

function startsWith(bytes, signature) {
  return bytes.length >= signature.length && signature.every((byte, place) => bytes[place] === byte);
}
