// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { base64urlToBytes, bytesToBase64url } from "../assets/base64url.js";
import { isAPointOnTheCurve, isReportKey, reportKey } from "../assets/report-key.js";
import { sampleInvitation } from "./samples.js";

const KEY_AS_SPECIFIED = sampleInvitation().reportKey;
const BYTES_AS_SPECIFIED = base64urlToBytes(KEY_AS_SPECIFIED);

test("the key in the specification is 65 bytes that start as an uncompressed point, written in 87 characters", () => {
  assert.ok(isReportKey(KEY_AS_SPECIFIED));
  assert.equal(BYTES_AS_SPECIFIED.length, 65);
  assert.equal(BYTES_AS_SPECIFIED[0], 4);
  assert.equal(KEY_AS_SPECIFIED.length, 87);
});

test("a key of another length is refused", () => {
  assert.ok(!isReportKey(bytesToBase64url(BYTES_AS_SPECIFIED.slice(0, 64))));
  assert.ok(!isReportKey(bytesToBase64url(Uint8Array.of(...BYTES_AS_SPECIFIED, 0))));
  assert.ok(!isReportKey(""));
});

test("a key that does not start as an uncompressed point is refused", () => {
  for (const firstByte of [0, 2, 3, 5]) {
    assert.ok(!isReportKey(bytesToBase64url(Uint8Array.of(firstByte, ...BYTES_AS_SPECIFIED.slice(1)))), String(firstByte));
  }
});

test("a key with padding, in the other alphabet or not text is refused, and the problem names the field", () => {
  assert.ok(!isReportKey(`${KEY_AS_SPECIFIED}=`));
  assert.ok(!isReportKey(KEY_AS_SPECIFIED.replaceAll("-", "+").replaceAll("_", "/")));
  assert.ok(!isReportKey(null));
  assert.deepEqual(reportKey()(KEY_AS_SPECIFIED, "invitation.reportKey"), []);
  assert.match(reportKey()("BAcH", "invitation.reportKey")[0], /^invitation\.reportKey must be the 65 bytes/);
});

test("the key in the specification is a point on the curve, as Web Crypto reads it", async () => {
  assert.equal(await isAPointOnTheCurve(KEY_AS_SPECIFIED), true);
});

test("65 bytes that start as an uncompressed point and are not on the curve are no point, though the format's own check passes them", async () => {
  const offTheCurve = bytesToBase64url(Uint8Array.of(4, ...new Uint8Array(64).fill(1)));
  assert.ok(isReportKey(offTheCurve));
  assert.equal(await isAPointOnTheCurve(offTheCurve), false);
  assert.equal(await isAPointOnTheCurve("not a key"), false);
});
