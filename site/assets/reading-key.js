// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes, bytesToBase64url } from "./base64url.js";
import { isReportKey } from "./report-key.js";

const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };
export const START_OF_A_KEPT_KEY_IN_A_FRAGMENT = "key=";
const START_OF_A_KEPT_KEY_IN_A_LINK = `#${START_OF_A_KEPT_KEY_IN_A_FRAGMENT}`;
const BYTE_COUNT_OF_AN_INVITATION_ID = 16;
const BYTE_COUNT_OF_A_READING_KEY = 32;
const COUNT_OF_PARTS_OF_A_KEPT_KEY = 3;

export async function makeReadingKey() {
  const pair = await crypto.subtle.generateKey(KEY_AGREEMENT_ON_P256, true, ["deriveBits"]);
  const reportKey = bytesToBase64url(new Uint8Array(await crypto.subtle.exportKey("raw", pair.publicKey)));
  const { d: readingKey } = await crypto.subtle.exportKey("jwk", pair.privateKey);
  return { reportKey, readingKey };
}

export function keptKey({ invitationId, readingKey, reportKey }) {
  return `${invitationId}.${readingKey}.${reportKey}`;
}

export function partsOfKeptKey(key) {
  const parts = typeof key === "string" ? key.split(".") : [];
  if (parts.length !== COUNT_OF_PARTS_OF_A_KEPT_KEY) {
    return null;
  }
  const [invitationId, readingKey, reportKey] = parts;
  const isWrittenAsSpecified =
    base64urlToBytes(invitationId)?.length === BYTE_COUNT_OF_AN_INVITATION_ID &&
    base64urlToBytes(readingKey)?.length === BYTE_COUNT_OF_A_READING_KEY &&
    isReportKey(reportKey);
  return isWrittenAsSpecified ? { invitationId, readingKey, reportKey } : null;
}

export function readingLink(key, reportPageAddress) {
  return `${reportPageAddress}${START_OF_A_KEPT_KEY_IN_A_LINK}${key}`;
}

export function keptKeyInReadingLink(link) {
  const whereTheKeyStarts = link.indexOf(START_OF_A_KEPT_KEY_IN_A_LINK);
  const key = whereTheKeyStarts === -1 ? link.trim() : link.slice(whereTheKeyStarts + START_OF_A_KEPT_KEY_IN_A_LINK.length).trim();
  return partsOfKeptKey(key) === null ? null : key;
}
