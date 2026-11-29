// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { bytesToBase64url } from "../assets/base64url.js";
import { carriesAReport, reportBytesInFragment } from "../assets/report-fragment.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const BYTES_OF_THE_REPORT_AS_SPECIFIED = new Uint8Array(readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url)));
const { keptKey, sealed } = sharedFormatFixture("sealed-report-cases.json");

function fragmentOf(bytes) {
  return `#${bytesToBase64url(bytes)}`;
}

test("an address with no fragment, or an empty one, carries no report", () => {
  for (const fragment of ["", "#"]) {
    assert.equal(carriesAReport(fragment), false);
  }
});

test("an address with a fragment carries a report to read", () => {
  assert.equal(carriesAReport(fragmentOf(BYTES_OF_THE_REPORT_AS_SPECIFIED)), true);
});

test("a sealed report in a fragment is carried byte for byte", () => {
  assert.equal(bytesToBase64url(reportBytesInFragment(`#${sealed}`)), sealed);
});

test("a reading key is never taken from an address: a fragment that holds one is read as a report, and gives no bytes", () => {
  for (const fragment of [`#key=${keptKey}`, `#${keptKey}`]) {
    assert.equal(carriesAReport(fragment), true);
    assert.equal(reportBytesInFragment(fragment), null);
  }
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
