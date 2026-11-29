// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes, bytesToBase64url } from "./base64url.js";
import { invitationAsItsLinkCarriesIt } from "./invitation.js";
import { isReportKey } from "./report-key.js";

const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };
const DIGEST_OF_AN_INVITATION = "SHA-256";
const BYTE_COUNT_OF_AN_INVITATION_ID = 16;
const BYTE_COUNT_OF_A_READING_KEY = 32;
const BYTE_COUNT_OF_A_DIGEST = 32;
const COUNT_OF_PARTS_OF_A_KEPT_KEY = 4;
const KEPT_KEY_SOMEWHERE_IN_A_TEXT = /(?<![A-Za-z0-9_.-])[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}\.[A-Za-z0-9_-]{87}\.[A-Za-z0-9_-]{43}(?![A-Za-z0-9_.-])/g;

export async function makeReadingKey() {
  const pair = await crypto.subtle.generateKey(KEY_AGREEMENT_ON_P256, true, ["deriveBits"]);
  const reportKey = bytesToBase64url(new Uint8Array(await crypto.subtle.exportKey("raw", pair.publicKey)));
  const { d: readingKey } = await crypto.subtle.exportKey("jwk", pair.privateKey);
  return { reportKey, readingKey };
}

export async function digestOfInvitation(invitation) {
  const asItsLinkCarriesIt = new TextEncoder().encode(invitationAsItsLinkCarriesIt(invitation));
  return bytesToBase64url(new Uint8Array(await crypto.subtle.digest(DIGEST_OF_AN_INVITATION, asItsLinkCarriesIt)));
}

export async function keptKeyOfInvitation(invitation, readingKey) {
  return keptKey({ invitationId: invitation.id, readingKey, reportKey: invitation.reportKey, invitationDigest: await digestOfInvitation(invitation) });
}

export function keptKey({ invitationId, readingKey, reportKey, invitationDigest }) {
  return `${invitationId}.${readingKey}.${reportKey}.${invitationDigest}`;
}

export function partsOfKeptKey(key) {
  const parts = typeof key === "string" ? key.split(".") : [];
  if (parts.length !== COUNT_OF_PARTS_OF_A_KEPT_KEY) {
    return null;
  }
  const [invitationId, readingKey, reportKey, invitationDigest] = parts;
  const isWrittenAsSpecified =
    base64urlToBytes(invitationId)?.length === BYTE_COUNT_OF_AN_INVITATION_ID &&
    base64urlToBytes(readingKey)?.length === BYTE_COUNT_OF_A_READING_KEY &&
    isReportKey(reportKey) &&
    base64urlToBytes(invitationDigest)?.length === BYTE_COUNT_OF_A_DIGEST;
  return isWrittenAsSpecified ? { invitationId, readingKey, reportKey, invitationDigest } : null;
}

export function keptKeyInText(text) {
  const keysWritten = (text.match(KEPT_KEY_SOMEWHERE_IN_A_TEXT) ?? []).filter((key) => partsOfKeptKey(key) !== null);
  return keysWritten.length === 1 ? keysWritten[0] : null;
}
