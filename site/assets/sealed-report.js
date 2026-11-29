// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes, bytesToBase64url } from "./base64url.js";
import { digestOfInvitation, partsOfKeptKey } from "./reading-key.js";
import { readReport } from "./report.js";
import { textOfUtf8 } from "./utf8.js";

const MARKER = Array.from("SAPIENS", (letter) => letter.charCodeAt(0));
const VERSION_OF_THE_SEAL = 2;
const HEADER_BYTE_COUNT = MARKER.length + 1 + 16;
const POINT_BYTE_COUNT = 65;
const COORDINATE_BYTE_COUNT = 32;
const CLEAR_BYTE_COUNT = HEADER_BYTE_COUNT + POINT_BYTE_COUNT;
const TAG_BYTE_COUNT = 16;
const BYTE_COUNT_OF_THE_STATED_LENGTH = 4;
const BYTE_COUNT_OF_A_BUCKET = 16_384;
const FEWEST_BYTES_OF_A_SEALED_REPORT = CLEAR_BYTE_COUNT + TAG_BYTE_COUNT;
const KEY_BYTE_COUNT = 32;
const NONCE_BYTE_COUNT = 12;
const BITS_IN_A_BYTE = 8;
const MOST_BYTES_OF_AN_UNPACKED_REPORT = 4_194_304;
const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };
const PACKING = "deflate-raw";

const PROBLEM_WITH_WHAT_WAS_SEALED = {
  notPadded: "What was sealed is not padded to a whole number of buckets with the length of the report stated in front.",
  notUnpacked: "What was sealed does not unpack to a report of a size this page reads.",
  unreadable: "What was sealed is not written as a report.",
  unknownVersion: "What was sealed is a report of a version this page does not know.",
};

export async function openSealedReport(sealed, keptKeysHeldFor) {
  if (sealed.length < FEWEST_BYTES_OF_A_SEALED_REPORT || !MARKER.every((byte, index) => sealed[index] === byte)) {
    return refused("notSealed");
  }
  if (sealed[MARKER.length] !== VERSION_OF_THE_SEAL) {
    return refused("unknownVersion");
  }
  const invitationId = bytesToBase64url(sealed.subarray(MARKER.length + 1, HEADER_BYTE_COUNT));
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
  const header = sealed.subarray(0, HEADER_BYTE_COUNT);
  const ephemeralPoint = sealed.subarray(HEADER_BYTE_COUNT, CLEAR_BYTE_COUNT);
  const reportPoint = base64urlToBytes(reportKey);
  try {
    const ephemeralKey = await crypto.subtle.importKey("raw", ephemeralPoint, KEY_AGREEMENT_ON_P256, false, []);
    const ownKey = await crypto.subtle.importKey("jwk", readingKeyAsJwk(readingKey, reportPoint), KEY_AGREEMENT_ON_P256, false, ["deriveBits"]);
    const secret = await crypto.subtle.deriveBits({ name: "ECDH", public: ephemeralKey }, ownKey, BITS_IN_A_BYTE * COORDINATE_BYTE_COUNT);
    const material = await crypto.subtle.importKey("raw", secret, "HKDF", false, ["deriveBits"]);
    const derivation = { name: "HKDF", hash: "SHA-256", salt: joined(ephemeralPoint, reportPoint), info: header };
    const keyAndNonce = new Uint8Array(await crypto.subtle.deriveBits(derivation, material, BITS_IN_A_BYTE * (KEY_BYTE_COUNT + NONCE_BYTE_COUNT)));
    const key = await crypto.subtle.importKey("raw", keyAndNonce.subarray(0, KEY_BYTE_COUNT), "AES-GCM", false, ["decrypt"]);
    const opening = {
      name: "AES-GCM",
      iv: keyAndNonce.subarray(KEY_BYTE_COUNT),
      additionalData: sealed.subarray(0, CLEAR_BYTE_COUNT),
      tagLength: BITS_IN_A_BYTE * TAG_BYTE_COUNT,
    };
    return new Uint8Array(await crypto.subtle.decrypt(opening, key, sealed.subarray(CLEAR_BYTE_COUNT)));
  } catch (refusal) {
    if (refusal instanceof DOMException) {
      return null;
    }
    throw refusal;
  }
}

function readingKeyAsJwk(readingKey, reportPoint) {
  return {
    kty: "EC",
    crv: "P-256",
    d: readingKey,
    x: bytesToBase64url(reportPoint.subarray(1, 1 + COORDINATE_BYTE_COUNT)),
    y: bytesToBase64url(reportPoint.subarray(1 + COORDINATE_BYTE_COUNT)),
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

function joined(first, second) {
  const whole = new Uint8Array(first.length + second.length);
  whole.set(first);
  whole.set(second, first.length);
  return whole;
}

function refused(reason, problems = []) {
  return { report: null, refusal: { reason, problems }, keptKey: null };
}
