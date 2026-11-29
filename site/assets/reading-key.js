// SPDX-License-Identifier: AGPL-3.0-only
import { bytesToBase64url } from "./base64url.js";

const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };
const START_OF_A_KEPT_KEY_IN_A_LINK = "#key=";

export async function makeReadingKey() {
  const pair = await crypto.subtle.generateKey(KEY_AGREEMENT_ON_P256, true, ["deriveBits"]);
  const reportKey = bytesToBase64url(new Uint8Array(await crypto.subtle.exportKey("raw", pair.publicKey)));
  const { d: readingKey } = await crypto.subtle.exportKey("jwk", pair.privateKey);
  return { reportKey, readingKey };
}

export function keptKey({ invitationId, readingKey, reportKey }) {
  return `${invitationId}.${readingKey}.${reportKey}`;
}

export function readingLink(key, reportPageAddress) {
  return `${reportPageAddress}${START_OF_A_KEPT_KEY_IN_A_LINK}${key}`;
}
