// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { bytesToBase64url } from "../assets/base64url.js";
import { carriesAKeptKey, carriesAReport, keptKeyInFragment, reportBytesInFragment } from "../assets/report-fragment.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const BYTES_OF_THE_REPORT_AS_SPECIFIED = new Uint8Array(readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url)));
const { keptKey, sealed, link } = sharedFormatFixture("sealed-report-cases.json");

function fragmentOf(bytes) {
  return `#${bytesToBase64url(bytes)}`;
}

test("an address with no fragment, or an empty one, carries no report and no key", () => {
  for (const fragment of ["", "#"]) {
    assert.equal(carriesAReport(fragment), false);
    assert.equal(carriesAKeptKey(fragment), false);
  }
});

test("an address with a fragment carries a report to read", () => {
  assert.equal(carriesAReport(fragmentOf(BYTES_OF_THE_REPORT_AS_SPECIFIED)), true);
  assert.equal(carriesAKeptKey(fragmentOf(BYTES_OF_THE_REPORT_AS_SPECIFIED)), false);
});

test("the link of the shared cases carries the sealed report, byte for byte", () => {
  const fragment = link.slice(link.indexOf("#"));
  assert.equal(carriesAReport(fragment), true);
  assert.equal(bytesToBase64url(reportBytesInFragment(fragment)), sealed);
});

test("a fragment that starts with key= is a reading link and carries no report", () => {
  assert.equal(carriesAKeptKey(`#key=${keptKey}`), true);
  assert.equal(carriesAReport(`#key=${keptKey}`), false);
  assert.equal(carriesAKeptKey("#key="), true);
});

test("the kept key of a reading link is read from its fragment", () => {
  assert.equal(keptKeyInFragment(`#key=${keptKey}`), keptKey);
  assert.equal(keptKeyInFragment(`key=${keptKey}`), keptKey);
});

test("a reading link that is not whole gives no key", () => {
  assert.equal(keptKeyInFragment("#key="), null);
  assert.equal(keptKeyInFragment(`#key=${keptKey.slice(0, -3)}`), null);
  assert.equal(keptKeyInFragment(`#key=${keptKey}&more`), null);
});

test("the bytes in a fragment are the bytes of the same file, with or without the leading #", () => {
  const payload = bytesToBase64url(BYTES_OF_THE_REPORT_AS_SPECIFIED);
  assert.deepEqual(reportBytesInFragment(`#${payload}`), BYTES_OF_THE_REPORT_AS_SPECIFIED);
  assert.deepEqual(reportBytesInFragment(payload), BYTES_OF_THE_REPORT_AS_SPECIFIED);
});

test("a fragment that is not base64url gives no bytes", () => {
  assert.equal(reportBytesInFragment("#not a report"), null);
  assert.equal(reportBytesInFragment("#AA=="), null);
});
