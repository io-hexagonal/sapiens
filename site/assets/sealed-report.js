// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes, bytesToBase64url } from "./base64url.js";
import { BYTE_COUNT_OF_AN_INVITATION_ID } from "./invitation.js";
import { digestOfInvitation, partsOfKeptKey } from "./reading-key.js";
import { BYTE_COUNT_OF_A_REPORT_KEY, KEY_AGREEMENT_ON_P256 } from "./report-key.js";
import { readReport } from "./report.js";
import { MARKER_OF_A_SEALED_REPORT } from "./sealed-report-marker.js";
import { textOfUtf8 } from "./utf8.js";

export const BYTES_OF_THE_MARKER = Uint8Array.from(MARKER_OF_A_SEALED_REPORT, (letter) => letter.charCodeAt(0));
export const VERSION_OF_THE_SEAL = 2;
const BYTE_COUNT_OF_THE_VERSION = 1;
export const START_OF_THE_VERSION = BYTES_OF_THE_MARKER.length;
export const START_OF_THE_INVITATION_ID = START_OF_THE_VERSION + BYTE_COUNT_OF_THE_VERSION;
export const BYTE_COUNT_OF_THE_HEADER = START_OF_THE_INVITATION_ID + BYTE_COUNT_OF_AN_INVITATION_ID;
export const BYTE_COUNT_OF_THE_EPHEMERAL_KEY = BYTE_COUNT_OF_A_REPORT_KEY;
const START_OF_THE_COORDINATES_IN_A_POINT = 1;
export const BYTE_COUNT_OF_A_COORDINATE = 32;
const START_OF_THE_SECOND_COORDINATE = START_OF_THE_COORDINATES_IN_A_POINT + BYTE_COUNT_OF_A_COORDINATE;
export const BYTE_COUNT_OF_THE_CLEAR_PART = BYTE_COUNT_OF_THE_HEADER + BYTE_COUNT_OF_THE_EPHEMERAL_KEY;
export const BYTE_COUNT_OF_THE_TAG = 16;
export const BYTE_COUNT_OF_THE_STATED_LENGTH = 4;
export const BYTE_COUNT_OF_A_BUCKET = 16_384;
const FEWEST_BYTES_OF_A_SEALED_REPORT = BYTE_COUNT_OF_THE_CLEAR_PART + BYTE_COUNT_OF_THE_TAG;
export const BYTE_COUNT_OF_THE_KEY = 32;
export const BYTE_COUNT_OF_THE_NONCE = 12;
export const BITS_IN_A_BYTE = 8;
const MOST_BYTES_OF_AN_UNPACKED_REPORT = 4_194_304;
export const PACKING = "deflate-raw";

const PROBLEM_WITH_WHAT_WAS_SEALED = {
  notPadded: "What was sealed is not padded to a whole number of buckets with the length of the report stated in front.",
  notUnpacked: "What was sealed does not unpack to a report of a size this page reads.",
  unreadable: "What was sealed is not written as a report.",
  unknownVersion: "What was sealed is a report of a version this page does not know.",
};

export async function openSealedReport(sealed, keptKeysHeldFor) {
  if (sealed.length < FEWEST_BYTES_OF_A_SEALED_REPORT || !BYTES_OF_THE_MARKER.every((byte, index) => sealed[index] === byte)) {
    return refused("notSealed");
  }
  if (sealed[START_OF_THE_VERSION] !== VERSION_OF_THE_SEAL) {
    return refused("unknownVersion");
  }
  const invitationId = bytesToBase64url(sealed.subarray(START_OF_THE_INVITATION_ID, BYTE_COUNT_OF_THE_HEADER));
  const keysHeld = keptKeysHeldFor(invitationId).filter((keptKey) => partsOfKeptKey(keptKey) !== null);
  if (keysHeld.length === 0) {
    return refused("noKey");
  }
  const keysOfThisInvitation = keysHeld.filter((keptKey) => partsOfKeptKey(keptKey).invitationId === invitationId);
  if (keysOfThisInvitation.length === 0) {
    return refused("otherInvitation");
  }
  const opening = await openedWithTheFirstKeyThatOpens(keysOfThisInvitation, sealed);
  if (opening === null) {
    return refused("changed");
  }
  const packed = packedReportIn(opening.padded);
  if (packed === null) {
    return refused("invalid", [PROBLEM_WITH_WHAT_WAS_SEALED.notPadded]);
  }
  const reportText = textOfUtf8(await unpacked(packed));
  if (reportText === null) {
    return refused("invalid", [PROBLEM_WITH_WHAT_WAS_SEALED.notUnpacked]);
  }
  const { report, refusal } = readReport(reportText);
  if (report === null) {
    return refused("invalid", refusal.reason === "invalid" ? refusal.problems : [PROBLEM_WITH_WHAT_WAS_SEALED[refusal.reason]]);
  }
  const isUnderTheInvitationAsItWasMade = await isTheInvitationTheKeyWasMadeWith(report.invitation, invitationId, partsOfKeptKey(opening.keptKey));
  return isUnderTheInvitationAsItWasMade ? { report, refusal: null, keptKey: opening.keptKey } : refused("invitationChanged");
}

async function openedWithTheFirstKeyThatOpens(keptKeys, sealed) {
  for (const keptKey of keptKeys) {
    const padded = await openedWith(partsOfKeptKey(keptKey), sealed);
    if (padded !== null) {
      return { padded, keptKey };
    }
  }
  return null;
}

function packedReportIn(padded) {
  if (padded.length === 0 || padded.length % BYTE_COUNT_OF_A_BUCKET !== 0) {
    return null;
  }
  const statedLength = new DataView(padded.buffer, padded.byteOffset, BYTE_COUNT_OF_THE_STATED_LENGTH).getUint32(0);
  const endOfTheReport = BYTE_COUNT_OF_THE_STATED_LENGTH + statedLength;
  const isPaddedWithZerosOnly = endOfTheReport <= padded.length && padded.subarray(endOfTheReport).every((byte) => byte === 0);
  const fillsItsLastBucket = padded.length - endOfTheReport < BYTE_COUNT_OF_A_BUCKET;
  return isPaddedWithZerosOnly && fillsItsLastBucket ? padded.subarray(BYTE_COUNT_OF_THE_STATED_LENGTH, endOfTheReport) : null;
}

async function isTheInvitationTheKeyWasMadeWith(invitation, invitationId, held) {
  return (
    invitation !== null &&
    invitation.id === invitationId &&
    invitation.reportKey === held.reportKey &&
    (await digestOfInvitation(invitation)) === held.invitationDigest
  );
}

async function openedWith({ readingKey, reportKey }, sealed) {
  const header = sealed.subarray(0, BYTE_COUNT_OF_THE_HEADER);
  const ephemeralPoint = sealed.subarray(BYTE_COUNT_OF_THE_HEADER, BYTE_COUNT_OF_THE_CLEAR_PART);
  const reportPoint = base64urlToBytes(reportKey);
  try {
    const ephemeralKey = await crypto.subtle.importKey("raw", ephemeralPoint, KEY_AGREEMENT_ON_P256, false, []);
    const ownKey = await crypto.subtle.importKey("jwk", readingKeyAsJwk(readingKey, reportPoint), KEY_AGREEMENT_ON_P256, false, ["deriveBits"]);
    const secret = await crypto.subtle.deriveBits({ name: "ECDH", public: ephemeralKey }, ownKey, BITS_IN_A_BYTE * BYTE_COUNT_OF_A_COORDINATE);
    const material = await crypto.subtle.importKey("raw", secret, "HKDF", false, ["deriveBits"]);
    const derivation = { name: "HKDF", hash: "SHA-256", salt: joined(ephemeralPoint, reportPoint), info: header };
    const keyAndNonce = new Uint8Array(await crypto.subtle.deriveBits(derivation, material, BITS_IN_A_BYTE * (BYTE_COUNT_OF_THE_KEY + BYTE_COUNT_OF_THE_NONCE)));
    const key = await crypto.subtle.importKey("raw", keyAndNonce.subarray(0, BYTE_COUNT_OF_THE_KEY), "AES-GCM", false, ["decrypt"]);
    const opening = {
      name: "AES-GCM",
      iv: keyAndNonce.subarray(BYTE_COUNT_OF_THE_KEY),
      additionalData: sealed.subarray(0, BYTE_COUNT_OF_THE_CLEAR_PART),
      tagLength: BITS_IN_A_BYTE * BYTE_COUNT_OF_THE_TAG,
    };
    return new Uint8Array(await crypto.subtle.decrypt(opening, key, sealed.subarray(BYTE_COUNT_OF_THE_CLEAR_PART)));
  } catch (refusal) {
    if (refusal instanceof DOMException) {
      return null;
    }
    throw refusal;
  }
}

export function readingKeyAsJwk(readingKey, reportPoint) {
  return {
    kty: "EC",
    crv: "P-256",
    d: readingKey,
    x: bytesToBase64url(reportPoint.subarray(START_OF_THE_COORDINATES_IN_A_POINT, START_OF_THE_SECOND_COORDINATE)),
    y: bytesToBase64url(reportPoint.subarray(START_OF_THE_SECOND_COORDINATE)),
  };
}

async function unpacked(packed) {
  const reader = new Blob([packed]).stream().pipeThrough(new DecompressionStream(PACKING)).getReader();
  const unpackedSoFar = new Uint8Array(MOST_BYTES_OF_AN_UNPACKED_REPORT);
  let byteCount = 0;
  try {
    for (let step = await reader.read(); !step.done; step = await reader.read()) {
      if (byteCount + step.value.length > MOST_BYTES_OF_AN_UNPACKED_REPORT) {
        await reader.cancel();
        return null;
      }
      unpackedSoFar.set(step.value, byteCount);
      byteCount += step.value.length;
    }
  } catch {
    return null;
  }
  return unpackedSoFar.subarray(0, byteCount);
}

export function joined(...parts) {
  const whole = new Uint8Array(parts.reduce((byteCount, part) => byteCount + part.length, 0));
  let byteCount = 0;
  for (const part of parts) {
    whole.set(part, byteCount);
    byteCount += part.length;
  }
  return whole;
}

function refused(reason, problems = []) {
  return { report: null, refusal: { reason, problems }, keptKey: null };
}
