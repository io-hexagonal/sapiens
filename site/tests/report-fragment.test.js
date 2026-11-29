// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { bytesToBase64url, textToBase64url } from "../assets/base64url.js";
import { readReport } from "../assets/report.js";
import { carriesAReport, readReportInFragment } from "../assets/report-fragment.js";
import { sampleInvitation, sampleReport } from "./samples.js";

const BYTES_OF_THE_REPORT_AS_SPECIFIED = readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url));

function fragmentOf(bytes) {
  return `#${bytesToBase64url(bytes)}`;
}

test("an address with no fragment, or an empty one, carries no report", () => {
  assert.equal(carriesAReport(""), false);
  assert.equal(carriesAReport("#"), false);
});

test("an address with a fragment carries a report to read", () => {
  assert.equal(carriesAReport(fragmentOf(BYTES_OF_THE_REPORT_AS_SPECIFIED)), true);
});

test("a report in the fragment is read exactly as the same bytes in a file", () => {
  assert.deepEqual(readReportInFragment(fragmentOf(BYTES_OF_THE_REPORT_AS_SPECIFIED)),
    readReport(BYTES_OF_THE_REPORT_AS_SPECIFIED.toString("utf8")));
  assert.notEqual(readReportInFragment(fragmentOf(BYTES_OF_THE_REPORT_AS_SPECIFIED)).report, null);
});

test("a fragment is read with or without its leading #", () => {
  const payload = bytesToBase64url(BYTES_OF_THE_REPORT_AS_SPECIFIED);
  assert.deepEqual(readReportInFragment(payload), readReportInFragment(`#${payload}`));
});

test("names written outside ASCII come back unchanged", () => {
  const report = sampleReport({ invitation: sampleInvitation({ interviewer: "Zoë Åström", company: "東京" }) });
  const { report: read } = readReportInFragment(`#${textToBase64url(JSON.stringify(report))}`);
  assert.equal(read.invitation.interviewer, "Zoë Åström");
  assert.equal(read.invitation.company, "東京");
});

test("a fragment that is not base64url is refused as a file that is not a report", () => {
  assert.deepEqual(readReportInFragment("#not a report"), { report: null, refusal: { reason: "unreadable", problems: [] } });
  assert.deepEqual(readReportInFragment("#AA=="), { report: null, refusal: { reason: "unreadable", problems: [] } });
});

test("bytes that are not UTF-8 are refused as a file that is not a report", () => {
  assert.deepEqual(readReportInFragment(fragmentOf(Uint8Array.of(0xff, 0xfe))), { report: null, refusal: { reason: "unreadable", problems: [] } });
});

test("a document that breaks the format is refused with the same problems as the same file", () => {
  const broken = JSON.stringify(sampleReport({ version: 2 }));
  assert.deepEqual(readReportInFragment(`#${textToBase64url(broken)}`), readReport(broken));
  const invalid = JSON.stringify(sampleReport({ timeline: "not a timeline" }));
  assert.deepEqual(readReportInFragment(`#${textToBase64url(invalid)}`), readReport(invalid));
  assert.equal(readReport(invalid).refusal.reason, "invalid");
});
