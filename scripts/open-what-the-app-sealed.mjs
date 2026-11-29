// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readReportBytes } from "../site/assets/report-bytes.js";
import { carriesAReport, reportBytesInFragment } from "../site/assets/report-fragment.js";
import { readReport } from "../site/assets/report.js";

const FORMATS = new URL("../core/fixtures/formats/", import.meta.url);
const STANDARD_INPUT = 0;
const { keptKey } = JSON.parse(readFileSync(new URL("sealed-report-cases.json", FORMATS), "utf8"));
const reportAsSpecified = readReport(readFileSync(new URL("report.json", FORMATS), "utf8")).report;
const fragment = new URL(readFileSync(STANDARD_INPUT, "utf8").trim()).hash;

assert.ok(carriesAReport(fragment));
const sealed = reportBytesInFragment(fragment);
const opened = await readReportBytes(sealed, () => keptKey);
assert.equal(opened.isSealed, true);
assert.equal(opened.refusal, null);
assert.deepEqual(opened.report, reportAsSpecified);

assert.equal((await readReportBytes(sealed, () => null)).refusal.reason, "noKey");
for (let index = 0; index < sealed.length; index += 1) {
  const changed = Uint8Array.from(sealed);
  changed[index] ^= 1;
  assert.notEqual((await readReportBytes(changed, () => keptKey)).refusal, null, `byte ${index} changed`);
}
console.log(`The site opened the ${sealed.length} bytes the app sealed, read from the link the app made, and refused them with any one byte changed.`);
