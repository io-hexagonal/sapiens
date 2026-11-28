// SPDX-License-Identifier: AGPL-3.0-only
const BASE64URL_CHARACTERS_ONLY = /^[A-Za-z0-9_-]*$/;

export function bytesToBase64url(bytes) {
  let binary = "";
  for (const byte of bytes) {
    binary += String.fromCharCode(byte);
  }
  return btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
}

export function base64urlToBytes(encoded) {
  if (typeof encoded !== "string" || !BASE64URL_CHARACTERS_ONLY.test(encoded) || encoded.length % 4 === 1) {
    return null;
  }
  const binary = atob(encoded.replaceAll("-", "+").replaceAll("_", "/"));
  const bytes = Uint8Array.from(binary, (character) => character.charCodeAt(0));
  const isCanonical = bytesToBase64url(bytes) === encoded;
  return isCanonical ? bytes : null;
}

export function textToBase64url(text) {
  return bytesToBase64url(new TextEncoder().encode(text));
}

export function base64urlToText(encoded) {
  const bytes = base64urlToBytes(encoded);
  if (bytes === null) {
    return null;
  }
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return null;
  }
}
