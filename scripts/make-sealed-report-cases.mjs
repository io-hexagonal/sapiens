// SPDX-License-Identifier: AGPL-3.0-only
import { createECDH } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { base64urlToBytes, bytesToBase64url } from "../site/assets/base64url.js";

const FORMATS = new URL("../core/fixtures/formats/", import.meta.url);
const CASES_FILE = "sealed-report-cases.json";
const REPORT_FILE = "report.json";
const NAME_OF_THIS_SCRIPT = "scripts/make-sealed-report-cases.mjs";
const REPORT_PAGE_OF_THE_EXAMPLE = "https://sapiens.example/report/";

const MARKER = new TextEncoder().encode("SAPIENS");
const VERSION = 1;
const HEADER_BYTE_COUNT = 24;
const POINT_BYTE_COUNT = 65;
const CLEAR_BYTE_COUNT = HEADER_BYTE_COUNT + POINT_BYTE_COUNT;
const TAG_BYTE_COUNT = 16;
const KEY_BYTE_COUNT = 32;
const NONCE_BYTE_COUNT = 12;
const SCALAR_BYTE_COUNT = 32;
const KEY_AGREEMENT_ON_P256 = { name: "ECDH", namedCurve: "P-256" };

const FIRST_BYTE_OF_THE_READING_KEY = 0x01;
const FIRST_BYTE_OF_ANOTHER_READING_KEY = 0x21;
const FIRST_BYTES_OF_THE_EPHEMERAL_KEYS = [0x41, 0x61, 0x81, 0xa1, 0xc1];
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
  const scalar = Uint8Array.from({ length: SCALAR_BYTE_COUNT }, (_, index) => firstByte + index);
  const curve = createECDH("prime256v1");
  curve.setPrivateKey(scalar);
  return { scalar, point: new Uint8Array(curve.getPublicKey()) };
}

function privateKeyOf({ scalar, point }) {
  const jwk = {
    kty: "EC",
    crv: "P-256",
    d: bytesToBase64url(scalar),
    x: bytesToBase64url(point.slice(1, 33)),
    y: bytesToBase64url(point.slice(33)),
  };
  return crypto.subtle.importKey("jwk", jwk, KEY_AGREEMENT_ON_P256, false, ["deriveBits"]);
}

async function packed(bytes) {
  const stream = new Blob([bytes]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

async function sealedPlaintext(plaintext, { invitationId, reportKey, ephemeral }) {
  const header = joined(MARKER, Uint8Array.of(VERSION), base64urlToBytes(invitationId));
  const clear = joined(header, ephemeral.point);
  const sealedTo = await crypto.subtle.importKey("raw", reportKey, KEY_AGREEMENT_ON_P256, false, []);
  const agreed = await crypto.subtle.deriveBits({ name: "ECDH", public: sealedTo }, await privateKeyOf(ephemeral), 256);
  const material = await crypto.subtle.importKey("raw", agreed, "HKDF", false, ["deriveBits"]);
  const derivation = { name: "HKDF", hash: "SHA-256", salt: joined(ephemeral.point, reportKey), info: header };
  const keyAndNonce = new Uint8Array(await crypto.subtle.deriveBits(derivation, material, 8 * (KEY_BYTE_COUNT + NONCE_BYTE_COUNT)));
  const key = await crypto.subtle.importKey("raw", keyAndNonce.slice(0, KEY_BYTE_COUNT), "AES-GCM", false, ["encrypt"]);
  const sealing = { name: "AES-GCM", iv: keyAndNonce.slice(KEY_BYTE_COUNT), additionalData: clear, tagLength: 8 * TAG_BYTE_COUNT };
  return joined(clear, new Uint8Array(await crypto.subtle.encrypt(sealing, key, plaintext)));
}

async function sealed(report, under) {
  return sealedPlaintext(await packed(report), under);
}

function withByteChangedAt(index, bytes) {
  const changed = bytes.slice();
  changed[index < 0 ? changed.length + index : index] ^= 0x01;
  return changed;
}

function keptKey(invitationId, { scalar, point }) {
  return `${invitationId}.${bytesToBase64url(scalar)}.${bytesToBase64url(point)}`;
}

const report = new Uint8Array(readFileSync(new URL(REPORT_FILE, FORMATS)));
const invitation = JSON.parse(new TextDecoder().decode(report)).invitation;
const reader = pairCountingFrom(FIRST_BYTE_OF_THE_READING_KEY);
const anotherReader = pairCountingFrom(FIRST_BYTE_OF_ANOTHER_READING_KEY);
const ephemerals = FIRST_BYTES_OF_THE_EPHEMERAL_KEYS.map(pairCountingFrom);

if (bytesToBase64url(reader.point) !== invitation.reportKey) {
  throw new Error(`${REPORT_FILE} names another report key than the one these cases are sealed to.`);
}

const asSpecified = await sealed(report, { invitationId: invitation.id, reportKey: reader.point, ephemeral: ephemerals[0] });
const held = keptKey(invitation.id, reader);
const underAnotherId = joined(asSpecified.slice(0, 8), base64urlToBytes(ANOTHER_INVITATION), asSpecified.slice(HEADER_BYTE_COUNT));
const withAnotherPoint = joined(asSpecified.slice(0, HEADER_BYTE_COUNT), ephemerals[1].point, asSpecified.slice(CLEAR_BYTE_COUNT));
const withNoPoint = joined(asSpecified.slice(0, HEADER_BYTE_COUNT + 1), new Uint8Array(POINT_BYTE_COUNT - 1), asSpecified.slice(CLEAR_BYTE_COUNT));
const sealedUnderAnotherInvitation = await sealed(report, { invitationId: ANOTHER_INVITATION, reportKey: reader.point, ephemeral: ephemerals[1] });
const sealedToAnotherKey = await sealed(report, { invitationId: invitation.id, reportKey: anotherReader.point, ephemeral: ephemerals[2] });
const notPacked = await sealedPlaintext(report, { invitationId: invitation.id, reportKey: reader.point, ephemeral: ephemerals[3] });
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
  refused("one byte of the report changed", "changed", withByteChangedAt(CLEAR_BYTE_COUNT, asSpecified)),
  refused("one byte in the middle of the report changed", "changed", withByteChangedAt(CLEAR_BYTE_COUNT + 200, asSpecified)),
  refused("one byte of the tag changed", "changed", withByteChangedAt(-1, asSpecified)),
  refused("the ephemeral key replaced with another point", "changed", withAnotherPoint),
  refused("the ephemeral key replaced with bytes that are no point", "changed", withNoPoint),
  refused("the ephemeral key no longer written as an uncompressed point", "changed", withByteChangedAt(HEADER_BYTE_COUNT, asSpecified)),
  refused("moved under another invitation's id, with a key held for that one", "changed", underAnotherId, keptKey(ANOTHER_INVITATION, reader)),
  refused("sealed under another invitation's id than the report inside names", "otherInvitation", sealedUnderAnotherInvitation, keptKey(ANOTHER_INVITATION, reader)),
  refused("sealed to another key than the report inside names", "otherInvitation", sealedToAnotherKey, keptKey(invitation.id, anotherReader)),
  refused("one byte added at the end", "changed", joined(asSpecified, Uint8Array.of(0))),
  refused("the last byte cut off", "changed", asSpecified.slice(0, -1)),
  refused("cut to the clear part and the tag, with no report between them", "changed", joined(asSpecified.slice(0, CLEAR_BYTE_COUNT), asSpecified.slice(-TAG_BYTE_COUNT))),
  refused("cut one byte shorter than a sealed report can be", "notSealed", asSpecified.slice(0, CLEAR_BYTE_COUNT + TAG_BYTE_COUNT - 1)),
  refused("nothing at all", "notSealed", new Uint8Array(0)),
  refused("another marker", "notSealed", withByteChangedAt(0, asSpecified)),
  refused("the report as the core wrote it, not sealed", "notSealed", report),
  refused("version 2", "unknownVersion", joined(asSpecified.slice(0, 7), Uint8Array.of(2), asSpecified.slice(8))),
  refused("version 0", "unknownVersion", joined(asSpecified.slice(0, 7), Uint8Array.of(0), asSpecified.slice(8))),
  refused("sealed without being packed first", "invalid", notPacked),
  refused("sealed around something that is not a report", "invalid", notAReport),
];

const document = {
  madeBy: NAME_OF_THIS_SCRIPT,
  report: REPORT_FILE,
  keptKey: held,
  sealed: bytesToBase64url(asSpecified),
  link: `${REPORT_PAGE_OF_THE_EXAMPLE}#${bytesToBase64url(asSpecified)}`,
  cases,
};

writeFileSync(new URL(CASES_FILE, FORMATS), `${JSON.stringify(document, null, 2)}\n`);
