// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { base64urlToBytes } from "../assets/base64url.js";
import { encodeInvitation } from "../assets/invitation.js";
import { digestOfInvitation, keptKey, keptKeyInText, keptKeyOfInvitation, makeReadingKey, partsOfKeptKey } from "../assets/reading-key.js";
import { isReportKey } from "../assets/report-key.js";
import { sampleInvitation } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const KEPT_KEY_OF_THE_SHARED_CASES = sharedFormatFixture("sealed-report-cases.json").keptKey;

test("a made pair is a report key the format accepts and a reading key of 32 bytes", async () => {
  const { reportKey, readingKey } = await makeReadingKey();
  assert.ok(isReportKey(reportKey));
  assert.equal(base64urlToBytes(readingKey).length, 32);
  assert.equal(readingKey.length, 43);
});

test("the reading key made opens what is agreed with the report key made beside it", async () => {
  const { reportKey, readingKey } = await makeReadingKey();
  const point = base64urlToBytes(reportKey);
  const curve = { name: "ECDH", namedCurve: "P-256" };
  const x = Buffer.from(point.slice(1, 33)).toString("base64url");
  const y = Buffer.from(point.slice(33)).toString("base64url");
  const mine = await crypto.subtle.importKey("jwk", { kty: "EC", crv: "P-256", d: readingKey, x, y }, curve, false, ["deriveBits"]);
  const theirs = await crypto.subtle.generateKey(curve, true, ["deriveBits"]);
  const sealedTo = await crypto.subtle.importKey("raw", point, curve, false, []);
  const agreedByTheWriter = await crypto.subtle.deriveBits({ name: "ECDH", public: sealedTo }, theirs.privateKey, 256);
  const agreedByTheReader = await crypto.subtle.deriveBits({ name: "ECDH", public: theirs.publicKey }, mine, 256);
  assert.deepEqual(new Uint8Array(agreedByTheReader), new Uint8Array(agreedByTheWriter));
});

test("two made pairs are not the same", async () => {
  assert.notEqual((await makeReadingKey()).readingKey, (await makeReadingKey()).readingKey);
});

test("a kept key is the invitation's id, the reading key, the report key and the invitation's digest, joined by dots", () => {
  const parts = { invitationId: "q3J8m0Yw2bq1sVfXkT9cUA", readingKey: "AQID", reportKey: "BAcH", invitationDigest: "CQoL" };
  assert.equal(keptKey(parts), "q3J8m0Yw2bq1sVfXkT9cUA.AQID.BAcH.CQoL");
});

test("the digest of an invitation is the SHA-256 of the JSON its link carries, as base64url", async () => {
  const invitation = sampleInvitation();
  const jsonTheLinkCarries = Buffer.from(encodeInvitation(invitation), "base64url");
  const expected = Buffer.from(await crypto.subtle.digest("SHA-256", jsonTheLinkCarries)).toString("base64url");
  assert.equal(await digestOfInvitation(invitation), expected);
  assert.equal(expected.length, 43);
});

test("the digest does not depend on the order an invitation's fields are held in, and changes with any field", async () => {
  const invitation = sampleInvitation();
  const inAnotherOrder = Object.fromEntries(Object.entries(invitation).reverse());
  assert.equal(await digestOfInvitation(inAnotherOrder), await digestOfInvitation(invitation));
  const changes = { policy: "allowed", level: "full", minutes: 5, startsAt: "2026-12-03T10:00:00Z", title: "Another", interviewerEmail: "someone@else.example", logo: "data:image/png;base64,iVBORw0KGgo=" };
  for (const [field, value] of Object.entries(changes)) {
    assert.notEqual(await digestOfInvitation(sampleInvitation({ [field]: value })), await digestOfInvitation(invitation), field);
  }
});

test("the kept key of the shared cases carries the digest of the invitation as specified", async () => {
  assert.equal(partsOfKeptKey(KEPT_KEY_OF_THE_SHARED_CASES).invitationDigest, await digestOfInvitation(sampleInvitation()));
  const [, readingKey] = KEPT_KEY_OF_THE_SHARED_CASES.split(".");
  assert.equal(await keptKeyOfInvitation(sampleInvitation(), readingKey), KEPT_KEY_OF_THE_SHARED_CASES);
});

test("a kept key is read back into the four parts it was written from", async () => {
  const made = { invitationId: "q3J8m0Yw2bq1sVfXkT9cUA", ...(await makeReadingKey()), invitationDigest: await digestOfInvitation(sampleInvitation()) };
  assert.deepEqual(partsOfKeptKey(keptKey(made)), made);
  assert.equal(partsOfKeptKey(KEPT_KEY_OF_THE_SHARED_CASES).invitationId, "q3J8m0Yw2bq1sVfXkT9cUA");
});

test("a kept key that is not four parts of exactly the specified forms is refused", () => {
  const [invitationId, readingKey, reportKey, invitationDigest] = KEPT_KEY_OF_THE_SHARED_CASES.split(".");
  const notKeptKeys = [
    "",
    "a.b.c.d",
    `${invitationId}.${readingKey}.${reportKey}`,
    `${KEPT_KEY_OF_THE_SHARED_CASES}.AA`,
    `${invitationId.slice(1)}.${readingKey}.${reportKey}.${invitationDigest}`,
    `${invitationId}.${readingKey}A.${reportKey}.${invitationDigest}`,
    `${invitationId}.${readingKey}.${reportKey.slice(0, -1)}.${invitationDigest}`,
    `${invitationId}.${readingKey}.A${reportKey.slice(1)}.${invitationDigest}`,
    `${invitationId}.${readingKey}.${reportKey}.${invitationDigest.slice(1)}`,
    `${invitationId}.${readingKey}.${reportKey}.${invitationDigest}=`,
    ` ${KEPT_KEY_OF_THE_SHARED_CASES}`,
    null,
    undefined,
    42,
  ];
  for (const notAKeptKey of notKeptKeys) {
    assert.equal(partsOfKeptKey(notAKeptKey), null, String(notAKeptKey));
  }
});

test("the kept key is found in a text that holds it, alone or among other words", () => {
  assert.equal(keptKeyInText(KEPT_KEY_OF_THE_SHARED_CASES), KEPT_KEY_OF_THE_SHARED_CASES);
  assert.equal(keptKeyInText(`  ${KEPT_KEY_OF_THE_SHARED_CASES}\r\n`), KEPT_KEY_OF_THE_SHARED_CASES);
  assert.equal(keptKeyInText(`My reading key:\n${KEPT_KEY_OF_THE_SHARED_CASES}\nKeep it.`), KEPT_KEY_OF_THE_SHARED_CASES);
});

test("a text that holds no whole kept key, or more than one, gives no key", () => {
  const another = KEPT_KEY_OF_THE_SHARED_CASES.replace(/^./, "A");
  const notOneKey = ["", "my key", KEPT_KEY_OF_THE_SHARED_CASES.slice(0, -3), `${KEPT_KEY_OF_THE_SHARED_CASES}AA`, `x${KEPT_KEY_OF_THE_SHARED_CASES}`, `${KEPT_KEY_OF_THE_SHARED_CASES}\n${another}`];
  for (const text of notOneKey) {
    assert.equal(keptKeyInText(text), null, text);
  }
});
