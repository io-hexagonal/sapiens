// SPDX-License-Identifier: AGPL-3.0-only
import { createECDH } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { base64urlToBytes, bytesToBase64url } from "../site/assets/base64url.js";
import { digestOfInvitation } from "../site/assets/reading-key.js";

const FORMATS = new URL("../core/fixtures/formats/", import.meta.url);
const CASES_FILE = "sealed-report-cases.json";
const REPORT_FILE = "report.json";
const NAME_OF_THIS_SCRIPT = "scripts/make-sealed-report-cases.mjs";

const MARKER_OF_A_SEALED_REPORT = new TextEncoder().encode("SAPIENS");
const VERSION_OF_THE_SEAL = 2;
const VERSION_OF_THE_SEAL_BEFORE_THIS_ONE = 1;
const BYTE_COUNT_OF_A_BUCKET = 16_384;
const BYTE_COUNT_OF_THE_STATED_LENGTH = 4;
const BYTE_COUNT_OF_THE_VERSION = 1;
const BYTE_COUNT_OF_AN_INVITATION_ID = 16;
const START_OF_THE_VERSION = MARKER_OF_A_SEALED_REPORT.length;
const START_OF_THE_INVITATION_ID = START_OF_THE_VERSION + BYTE_COUNT_OF_THE_VERSION;
const BYTE_COUNT_OF_THE_HEADER = START_OF_THE_INVITATION_ID + BYTE_COUNT_OF_AN_INVITATION_ID;
const BYTE_COUNT_OF_THE_EPHEMERAL_KEY = 65;
const BYTE_COUNT_OF_THE_CLEAR_PART = BYTE_COUNT_OF_THE_HEADER + BYTE_COUNT_OF_THE_EPHEMERAL_KEY;
const BYTE_COUNT_OF_THE_TAG = 16;
const BYTE_COUNT_OF_THE_KEY = 32;
const BYTE_COUNT_OF_THE_NONCE = 12;
const BYTE_COUNT_OF_A_SCALAR = 32;
const START_OF_THE_COORDINATES_IN_A_POINT = 1;
const BYTE_COUNT_OF_A_COORDINATE = 32;
const START_OF_THE_SECOND_COORDINATE = START_OF_THE_COORDINATES_IN_A_POINT + BYTE_COUNT_OF_A_COORDINATE;
const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };

const FIRST_BYTE_OF_THE_READING_KEY = 0x01;
const FIRST_BYTE_OF_ANOTHER_READING_KEY = 0x21;
const FIRST_BYTES_OF_THE_EPHEMERAL_KEYS = [0x41, 0x61, 0x81, 0xa1, 0xc1, 0x31, 0x51, 0x71, 0x91, 0xb1, 0xd1, 0x11, 0x13];
const ANOTHER_INVITATION = "AAECAwQFBgcICQoLDA0ODw";

function joined(...parts) {
  const whole = new Uint8Array(parts.reduce((count, part) => count + part.length, 0));
  let offset = 0;
  for (const part of parts) {
    whole.set(part, offset);
    offset += part.length;
  }
  return whole;
}

function pairCountingFrom(firstByte) {
  const scalar = Uint8Array.from({ length: BYTE_COUNT_OF_A_SCALAR }, (_, index) => firstByte + index);
  const curve = createECDH("prime256v1");
  curve.setPrivateKey(scalar);
  return { scalar, point: new Uint8Array(curve.getPublicKey()) };
}

function privateKeyOf({ scalar, point }) {
  const jwk = {
    kty: "EC",
    crv: "P-256",
    d: bytesToBase64url(scalar),
    x: bytesToBase64url(point.slice(START_OF_THE_COORDINATES_IN_A_POINT, START_OF_THE_SECOND_COORDINATE)),
    y: bytesToBase64url(point.slice(START_OF_THE_SECOND_COORDINATE)),
  };
  return crypto.subtle.importKey("jwk", jwk, KEY_AGREEMENT_ON_P256, false, ["deriveBits"]);
}

async function packed(bytes) {
  const stream = new Blob([bytes]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

async function sealedPlaintext(plaintext, { invitationId, reportKey, ephemeral }) {
  const header = joined(MARKER_OF_A_SEALED_REPORT, Uint8Array.of(VERSION_OF_THE_SEAL), base64urlToBytes(invitationId));
  const clear = joined(header, ephemeral.point);
  const sealedTo = await crypto.subtle.importKey("raw", reportKey, KEY_AGREEMENT_ON_P256, false, []);
  const agreed = await crypto.subtle.deriveBits({ name: "ECDH", public: sealedTo }, await privateKeyOf(ephemeral), 256);
  const material = await crypto.subtle.importKey("raw", agreed, "HKDF", false, ["deriveBits"]);
  const derivation = { name: "HKDF", hash: "SHA-256", salt: joined(ephemeral.point, reportKey), info: header };
  const keyAndNonce = new Uint8Array(await crypto.subtle.deriveBits(derivation, material, 8 * (BYTE_COUNT_OF_THE_KEY + BYTE_COUNT_OF_THE_NONCE)));
  const key = await crypto.subtle.importKey("raw", keyAndNonce.slice(0, BYTE_COUNT_OF_THE_KEY), "AES-GCM", false, ["encrypt"]);
  const sealing = { name: "AES-GCM", iv: keyAndNonce.slice(BYTE_COUNT_OF_THE_KEY), additionalData: clear, tagLength: 8 * BYTE_COUNT_OF_THE_TAG };
  return joined(clear, new Uint8Array(await crypto.subtle.encrypt(sealing, key, plaintext)));
}

function padded(packedReport, { statedLength = packedReport.length, byteCount = paddedByteCountOf(packedReport) } = {}) {
  const whole = new Uint8Array(byteCount);
  new DataView(whole.buffer).setUint32(0, statedLength);
  whole.set(packedReport, BYTE_COUNT_OF_THE_STATED_LENGTH);
  return whole;
}

function paddedByteCountOf(packedReport) {
  return Math.ceil((BYTE_COUNT_OF_THE_STATED_LENGTH + packedReport.length) / BYTE_COUNT_OF_A_BUCKET) * BYTE_COUNT_OF_A_BUCKET;
}

async function sealed(report, under) {
  return sealedPlaintext(padded(await packed(report)), under);
}

function reportUnderInvitationWith(changes) {
  const changed = JSON.parse(new TextDecoder().decode(report));
  Object.assign(changed.invitation, changes);
  return new TextEncoder().encode(JSON.stringify(changed));
}

function withByteChangedAt(index, bytes) {
  const changed = bytes.slice();
  changed[index < 0 ? changed.length + index : index] ^= 0x01;
  return changed;
}

function keptKey(invitationId, { scalar, point }) {
  return `${invitationId}.${bytesToBase64url(scalar)}.${bytesToBase64url(point)}.${digestOfTheInvitation}`;
}

const report = new Uint8Array(readFileSync(new URL(REPORT_FILE, FORMATS)));
const invitation = JSON.parse(new TextDecoder().decode(report)).invitation;
const digestOfTheInvitation = await digestOfInvitation(invitation);
const reader = pairCountingFrom(FIRST_BYTE_OF_THE_READING_KEY);
const anotherReader = pairCountingFrom(FIRST_BYTE_OF_ANOTHER_READING_KEY);
const ephemerals = FIRST_BYTES_OF_THE_EPHEMERAL_KEYS.map(pairCountingFrom);

if (bytesToBase64url(reader.point) !== invitation.reportKey) {
  throw new Error(`${REPORT_FILE} names another report key than the one these cases are sealed to.`);
}

const asSpecified = await sealed(report, { invitationId: invitation.id, reportKey: reader.point, ephemeral: ephemerals[0] });
const held = keptKey(invitation.id, reader);
const underAnotherId = joined(asSpecified.slice(0, START_OF_THE_INVITATION_ID), base64urlToBytes(ANOTHER_INVITATION), asSpecified.slice(BYTE_COUNT_OF_THE_HEADER));
const withAnotherPoint = joined(asSpecified.slice(0, BYTE_COUNT_OF_THE_HEADER), ephemerals[1].point, asSpecified.slice(BYTE_COUNT_OF_THE_CLEAR_PART));
const withNoPoint = joined(asSpecified.slice(0, BYTE_COUNT_OF_THE_HEADER + 1), new Uint8Array(BYTE_COUNT_OF_THE_EPHEMERAL_KEY - 1), asSpecified.slice(BYTE_COUNT_OF_THE_CLEAR_PART));
const sealedUnderAnotherInvitation = await sealed(report, { invitationId: ANOTHER_INVITATION, reportKey: reader.point, ephemeral: ephemerals[1] });
const sealedToAnotherKey = await sealed(report, { invitationId: invitation.id, reportKey: anotherReader.point, ephemeral: ephemerals[2] });
const toTheReader = (ephemeral) => ({ invitationId: invitation.id, reportKey: reader.point, ephemeral });
const packedReport = await packed(report);
const notPacked = await sealedPlaintext(padded(report), toTheReader(ephemerals[3]));
const notPadded = await sealedPlaintext(packedReport, toTheReader(ephemerals[5]));
const paddedWithAByteThatIsNotZero = await sealedPlaintext(withByteChangedAt(-1, padded(packedReport)), toTheReader(ephemerals[6]));
const statingMoreThanWasSealed = await sealedPlaintext(padded(packedReport, { statedLength: BYTE_COUNT_OF_A_BUCKET }), toTheReader(ephemerals[7]));
const paddedByOneBucketMoreThanItNeeds = await sealedPlaintext(padded(packedReport, { byteCount: 2 * BYTE_COUNT_OF_A_BUCKET }), toTheReader(ephemerals[8]));
const underAnInvitationChangedIn = async (changes, ephemeral) => sealed(reportUnderInvitationWith(changes), toTheReader(ephemeral));
const withAnotherPolicy = await underAnInvitationChangedIn({ policy: "allowed" }, ephemerals[9]);
const withAnotherLevel = await underAnInvitationChangedIn({ level: "full" }, ephemerals[10]);
const withFewerMinutes = await underAnInvitationChangedIn({ minutes: 5 }, ephemerals[11]);
const withAnotherStart = await underAnInvitationChangedIn({ startsAt: "2026-12-03T10:00:00Z" }, ephemerals[12]);
const notAReport = await sealed(new TextEncoder().encode("{}"), { invitationId: invitation.id, reportKey: reader.point, ephemeral: ephemerals[4] });

function opened(name, bytes, keyHeld = held) {
  return { case: name, sealed: bytesToBase64url(bytes), keptKey: keyHeld, isOpened: true };
}

function refused(name, refusal, bytes, keyHeld = held) {
  return { case: name, sealed: bytesToBase64url(bytes), keptKey: keyHeld, isOpened: false, refusal };
}

const cases = [
  opened("the sealed report as specified", asSpecified),
  refused("no key held for the invitation", "noKey", asSpecified, null),
  refused("a key held for another invitation", "otherInvitation", asSpecified, keptKey(ANOTHER_INVITATION, reader)),
  refused("another key held under the same invitation", "changed", asSpecified, keptKey(invitation.id, anotherReader)),
  refused("one byte of the report changed", "changed", withByteChangedAt(BYTE_COUNT_OF_THE_CLEAR_PART, asSpecified)),
  refused("one byte in the middle of the report changed", "changed", withByteChangedAt(BYTE_COUNT_OF_THE_CLEAR_PART + 200, asSpecified)),
  refused("one byte of the tag changed", "changed", withByteChangedAt(-1, asSpecified)),
  refused("the ephemeral key replaced with another point", "changed", withAnotherPoint),
  refused("the ephemeral key replaced with bytes that are no point", "changed", withNoPoint),
  refused("the ephemeral key no longer written as an uncompressed point", "changed", withByteChangedAt(BYTE_COUNT_OF_THE_HEADER, asSpecified)),
  refused("moved under another invitation's id, with a key held for that one", "changed", underAnotherId, keptKey(ANOTHER_INVITATION, reader)),
  refused("sealed under another invitation's id than the report inside names", "invitationChanged", sealedUnderAnotherInvitation, keptKey(ANOTHER_INVITATION, reader)),
  refused("sealed to another key than the report inside names", "invitationChanged", sealedToAnotherKey, keptKey(invitation.id, anotherReader)),
  refused("sealed under the invitation with its policy changed to allow AI tools", "invitationChanged", withAnotherPolicy),
  refused("sealed under the invitation with its level changed", "invitationChanged", withAnotherLevel),
  refused("sealed under the invitation with its minutes changed", "invitationChanged", withFewerMinutes),
  refused("sealed under the invitation with its start changed", "invitationChanged", withAnotherStart),
  refused("one byte added at the end", "changed", joined(asSpecified, Uint8Array.of(0))),
  refused("the last byte cut off", "changed", asSpecified.slice(0, -1)),
  refused("cut to the clear part and the tag, with no report between them", "changed", joined(asSpecified.slice(0, BYTE_COUNT_OF_THE_CLEAR_PART), asSpecified.slice(-BYTE_COUNT_OF_THE_TAG))),
  refused("cut one byte shorter than a sealed report can be", "notSealed", asSpecified.slice(0, BYTE_COUNT_OF_THE_CLEAR_PART + BYTE_COUNT_OF_THE_TAG - 1)),
  refused("nothing at all", "notSealed", new Uint8Array(0)),
  refused("another marker", "notSealed", withByteChangedAt(0, asSpecified)),
  refused("the report as the core wrote it, not sealed", "notSealed", report),
  refused("the version of the seal before this one", "unknownVersion", joined(asSpecified.slice(0, START_OF_THE_VERSION), Uint8Array.of(VERSION_OF_THE_SEAL_BEFORE_THIS_ONE), asSpecified.slice(START_OF_THE_INVITATION_ID))),
  refused("version 3", "unknownVersion", joined(asSpecified.slice(0, START_OF_THE_VERSION), Uint8Array.of(3), asSpecified.slice(START_OF_THE_INVITATION_ID))),
  refused("version 0", "unknownVersion", joined(asSpecified.slice(0, START_OF_THE_VERSION), Uint8Array.of(0), asSpecified.slice(START_OF_THE_INVITATION_ID))),
  refused("sealed without being packed first", "invalid", notPacked),
  refused("sealed without being padded", "invalid", notPadded),
  refused("padded with a byte that is not zero", "invalid", paddedWithAByteThatIsNotZero),
  refused("stating a longer report than was sealed", "invalid", statingMoreThanWasSealed),
  refused("padded by one bucket more than the report needs", "invalid", paddedByOneBucketMoreThanItNeeds),
  refused("sealed around something that is not a report", "invalid", notAReport),
];

const document = {
  madeBy: NAME_OF_THIS_SCRIPT,
  report: REPORT_FILE,
  keptKey: held,
  sealed: bytesToBase64url(asSpecified),
  cases,
};

writeFileSync(new URL(CASES_FILE, FORMATS), `${JSON.stringify(document, null, 2)}\n`);
