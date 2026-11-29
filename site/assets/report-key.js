// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes } from "./base64url.js";

export const BYTE_COUNT_OF_A_REPORT_KEY = 65;
const FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT = 0x04;
export const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };

export function isReportKey(value) {
  const bytes = base64urlToBytes(value);
  return bytes !== null && bytes.length === BYTE_COUNT_OF_A_REPORT_KEY && bytes[0] === FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT;
}

export function reportKey() {
  return (value, path) =>
    isReportKey(value)
      ? []
      : [`${path} must be the ${BYTE_COUNT_OF_A_REPORT_KEY} bytes of an uncompressed P-256 point as base64url without padding.`];
}

export async function isAPointOnTheCurve(value) {
  if (!isReportKey(value)) {
    return false;
  }
  try {
    await crypto.subtle.importKey("raw", base64urlToBytes(value), KEY_AGREEMENT_ON_P256, false, []);
    return true;
  } catch (refusal) {
    if (refusal instanceof DOMException) {
      return false;
    }
    throw refusal;
  }
}
