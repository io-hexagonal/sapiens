// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { base64urlToBytes } from "../assets/base64url.js";
import { keptKey, makeReadingKey, readingLink } from "../assets/reading-key.js";
import { isReportKey } from "../assets/report-key.js";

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
