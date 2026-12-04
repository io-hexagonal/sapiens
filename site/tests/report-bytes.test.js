// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { base64urlToBytes } from "../assets/base64url.js";
import { readReport } from "../assets/report.js";
import { readReportBytes } from "../assets/report-bytes.js";
import { sampleInvitation, sampleRehearsal, sampleReport } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const TEXT_OF_THE_REPORT_AS_SPECIFIED = readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url), "utf8");
const { cases, keptKey, sealed } = sharedFormatFixture("sealed-report-cases.json");
const UNREADABLE = { report: null, refusal: { reason: "unreadable", problems: [] }, isSealed: false, keptKey: null };

function bytesOf(text) {
  return new TextEncoder().encode(text);
}

function holdingNoKey() {
  return [];
}

test("a sealed report is opened with the key held for its invitation and said to be sealed", async () => {
  const reading = await readReportBytes(base64urlToBytes(sealed), () => [keptKey]);
  assert.equal(reading.isSealed, true);
  assert.equal(reading.refusal, null);
  assert.equal(reading.keptKey, keptKey);
  assert.deepEqual(reading.report, readReport(TEXT_OF_THE_REPORT_AS_SPECIFIED).report);
});

test("a sealed report that does not open is refused as a sealed report, for the reason its case gives", async () => {
  for (const sealedCase of cases.filter((one) => !one.isOpened && one.refusal !== "notSealed")) {
    const reading = await readReportBytes(base64urlToBytes(sealedCase.sealed), () => (sealedCase.keptKey === null ? [] : [sealedCase.keptKey]));
    assert.equal(reading.report, null, sealedCase.case);
    assert.equal(reading.isSealed, true, sealedCase.case);
    assert.equal(reading.refusal.reason, sealedCase.refusal, sealedCase.case);
  }
});

test("a plain report is read as the same text, and said not to be sealed", async () => {
  const reading = await readReportBytes(bytesOf(TEXT_OF_THE_REPORT_AS_SPECIFIED), () => [keptKey]);
  assert.deepEqual(reading, { ...readReport(TEXT_OF_THE_REPORT_AS_SPECIFIED), isSealed: false, keptKey: null });
  assert.notEqual(reading.report, null);
});

test("a rehearsal with no invitation is read with no key at all", async () => {
  const rehearsal = sampleRehearsal({ invitation: null, apps: [] });
  const reading = await readReportBytes(bytesOf(JSON.stringify(rehearsal)), holdingNoKey);
  assert.deepEqual(reading.report, rehearsal);
  assert.equal(reading.isSealed, false);
});

test("names written outside ASCII come back unchanged", async () => {
  const report = sampleReport({ invitation: sampleInvitation({ interviewer: "Zoë Åström", company: "東京" }) });
  const { report: read } = await readReportBytes(bytesOf(JSON.stringify(report)), holdingNoKey);
  assert.equal(read.invitation.interviewer, "Zoë Åström");
  assert.equal(read.invitation.company, "東京");
});

test("a plain document that breaks the format is refused with the same problems as the same text", async () => {
  for (const broken of [sampleReport({ version: 2 }), sampleReport({ timeline: "not a timeline" })]) {
    const text = JSON.stringify(broken);
    assert.deepEqual(await readReportBytes(bytesOf(text), holdingNoKey), { ...readReport(text), isSealed: false, keptKey: null });
  }
});

test("bytes that are neither sealed nor UTF-8, and no bytes at all, are refused as no report", async () => {
  assert.deepEqual(await readReportBytes(Uint8Array.of(0xff, 0xfe), holdingNoKey), UNREADABLE);
  assert.deepEqual(await readReportBytes(new Uint8Array(0), holdingNoKey), UNREADABLE);
  assert.deepEqual(await readReportBytes(null, holdingNoKey), UNREADABLE);
});

test("in a browser that lacks what opening a report needs, the report is refused in words and nothing is thrown", async () => {
  const unpacking = globalThis.DecompressionStream;
  const wellFormed = String.prototype.isWellFormed;
  try {
    delete globalThis.DecompressionStream;
    const sealedReading = await readReportBytes(base64urlToBytes(sealed), () => [keptKey]);
    assert.deepEqual(sealedReading, { report: null, refusal: { reason: "browserCannotRead", problems: [] }, isSealed: false, keptKey: null });
    globalThis.DecompressionStream = unpacking;
    delete String.prototype.isWellFormed;
    const plainReading = await readReportBytes(bytesOf(TEXT_OF_THE_REPORT_AS_SPECIFIED), holdingNoKey);
    assert.equal(plainReading.report, null);
    assert.equal(plainReading.refusal.reason, "browserCannotRead");
  } finally {
    globalThis.DecompressionStream = unpacking;
    String.prototype.isWellFormed = wellFormed;
  }
  assert.equal((await readReportBytes(base64urlToBytes(sealed), () => [keptKey])).refusal, null);
});

test("a reader of kept keys that fails refuses the report in words", async () => {
  const reading = await readReportBytes(base64urlToBytes(sealed), () => {
    throw new TypeError("storage is not there");
  });
  assert.equal(reading.refusal.reason, "browserCannotRead");
});

test("a sealed report cut shorter than one can be is refused as no report, and never shown", async () => {
  const cut = cases.find((one) => one.case === "cut one byte shorter than a sealed report can be");
  assert.deepEqual(await readReportBytes(base64urlToBytes(cut.sealed), () => [cut.keptKey]), UNREADABLE);
});
