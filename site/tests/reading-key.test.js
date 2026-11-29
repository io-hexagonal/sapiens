// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { base64urlToBytes } from "../assets/base64url.js";
import { keptKey, keptKeyInReadingLink, makeReadingKey, partsOfKeptKey, readingLink } from "../assets/reading-key.js";
import { isReportKey } from "../assets/report-key.js";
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

test("a kept key is the invitation's id, the reading key and the report key, joined by dots", () => {
  assert.equal(keptKey({ invitationId: "q3J8m0Yw2bq1sVfXkT9cUA", readingKey: "AQID", reportKey: "BAcH" }), "q3J8m0Yw2bq1sVfXkT9cUA.AQID.BAcH");
});

test("a reading link carries the kept key after the # of the report page, where a browser sends it nowhere", () => {
  assert.equal(readingLink("id.d.Q", "https://sapiens.example/report/"), "https://sapiens.example/report/#key=id.d.Q");
});

test("a kept key is read back into the three parts it was written from", async () => {
  const made = { invitationId: "q3J8m0Yw2bq1sVfXkT9cUA", ...(await makeReadingKey()) };
  assert.deepEqual(partsOfKeptKey(keptKey(made)), made);
  assert.equal(partsOfKeptKey(KEPT_KEY_OF_THE_SHARED_CASES).invitationId, "q3J8m0Yw2bq1sVfXkT9cUA");
});

test("a kept key that is not three parts of exactly the specified forms is refused", () => {
  const [invitationId, readingKey, reportKey] = KEPT_KEY_OF_THE_SHARED_CASES.split(".");
  const notKeptKeys = [
    "",
    "a.b.c",
    `${invitationId}.${readingKey}`,
    `${KEPT_KEY_OF_THE_SHARED_CASES}.AA`,
    `${invitationId.slice(1)}.${readingKey}.${reportKey}`,
    `${invitationId}.${readingKey}A.${reportKey}`,
    `${invitationId}.${readingKey}.${reportKey.slice(0, -1)}`,
    `${invitationId}.${readingKey}.A${reportKey.slice(1)}`,
    `${invitationId}.${readingKey}.${reportKey}=`,
    ` ${KEPT_KEY_OF_THE_SHARED_CASES}`,
    null,
    undefined,
    42,
  ];
  for (const notAKeptKey of notKeptKeys) {
    assert.equal(partsOfKeptKey(notAKeptKey), null, String(notAKeptKey));
  }
});

test("the kept key is read out of a reading link, and out of a kept key given alone", () => {
  const link = readingLink(KEPT_KEY_OF_THE_SHARED_CASES, "https://sapiens.example/report/");
  assert.equal(keptKeyInReadingLink(link), KEPT_KEY_OF_THE_SHARED_CASES);
  assert.equal(keptKeyInReadingLink(`  ${link}\n`), KEPT_KEY_OF_THE_SHARED_CASES);
  assert.equal(keptKeyInReadingLink(KEPT_KEY_OF_THE_SHARED_CASES), KEPT_KEY_OF_THE_SHARED_CASES);
});

test("what is not a whole reading link gives no key", () => {
  for (const notAReadingLink of ["", "https://sapiens.example/report/", "https://sapiens.example/report/#key=", `https://sapiens.example/report/#${KEPT_KEY_OF_THE_SHARED_CASES.slice(0, 60)}`]) {
    assert.equal(keptKeyInReadingLink(notAReadingLink), null, notAReadingLink);
  }
});
