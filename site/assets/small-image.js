// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes, bytesToBase64url } from "./base64url.js";

export const PNG = "image/png";
export const WEBP = "image/webp";

const DATA_URL_START = "data:";
const BASE64_MARKER = ";base64,";
const SYMBOLS_PER_GROUP = 4;
const STANDARD_BASE64 = /^[A-Za-z0-9+/]*(?:={1,2})?$/;
export const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const RIFF_MARKER = [0x52, 0x49, 0x46, 0x46];
const WEBP_MARKER = [0x57, 0x45, 0x42, 0x50];
const START_OF_THE_FORMAT_NAME_IN_A_RIFF_FILE = 8;
const HAS_THE_SIGNATURE_OF_MEDIA_TYPE = {
  [PNG]: (bytes) => startsWith(bytes, PNG_SIGNATURE),
  [WEBP]: (bytes) => startsWith(bytes, RIFF_MARKER) && startsWith(bytes.subarray(START_OF_THE_FORMAT_NAME_IN_A_RIFF_FILE), WEBP_MARKER),
};

export function problemWithSmallImage(value, { mediaTypes, mostBytes }) {
  if (typeof value !== "string" || !value.startsWith(DATA_URL_START) || !value.includes(BASE64_MARKER)) {
    return "notADataUrl";
  }
  const markerAt = value.indexOf(BASE64_MARKER);
  const mediaType = value.slice(DATA_URL_START.length, markerAt);
  if (!mediaTypes.includes(mediaType)) {
    return "mediaType";
  }
  const bytes = standardBase64ToBytes(value.slice(markerAt + BASE64_MARKER.length));
  if (bytes === null) {
    return "base64";
  }
  if (bytes.length > mostBytes) {
    return "tooLarge";
  }
  return HAS_THE_SIGNATURE_OF_MEDIA_TYPE[mediaType](bytes) ? null : "notTheImageItNames";
}

export function pngDataUrlOf(bytes) {
  return `${DATA_URL_START}${PNG}${BASE64_MARKER}${bytesToStandardBase64(bytes)}`;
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
