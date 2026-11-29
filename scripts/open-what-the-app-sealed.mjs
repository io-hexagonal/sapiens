// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { base64urlToBytes } from "../site/assets/base64url.js";
import { readReportBytes } from "../site/assets/report-bytes.js";
import { readReport } from "../site/assets/report.js";

const FORMATS = new URL("../core/fixtures/formats/", import.meta.url);
const STANDARD_INPUT = 0;
const BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END = 400;
const BYTES_BETWEEN_THE_ONES_CHANGED_IN_THE_MIDDLE = 61;
const { keptKey } = JSON.parse(readFileSync(new URL("sealed-report-cases.json", FORMATS), "utf8"));
const reportAsSpecified = readReport(readFileSync(new URL("report.json", FORMATS), "utf8")).report;
const sealed = base64urlToBytes(readFileSync(STANDARD_INPUT, "utf8").trim());

assert.notEqual(sealed, null);
const opened = await readReportBytes(sealed, () => [keptKey]);
assert.equal(opened.isSealed, true);
assert.equal(opened.refusal, null);
assert.deepEqual(opened.report, reportAsSpecified);

assert.equal((await readReportBytes(sealed, () => [])).refusal.reason, "noKey");
const isNearAnEnd = (index) => index < BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END || index >= sealed.length - BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END;
const placesChanged = Array.from(sealed.keys()).filter((index) => isNearAnEnd(index) || index % BYTES_BETWEEN_THE_ONES_CHANGED_IN_THE_MIDDLE === 0);
for (const index of placesChanged) {
  const changed = Uint8Array.from(sealed);
  changed[index] ^= 1;
  assert.notEqual((await readReportBytes(changed, () => [keptKey])).refusal, null, `byte ${index} changed`);
}
console.log(`The site opened the ${sealed.length} bytes the app sealed, and refused them with one byte changed in each of ${placesChanged.length} places.`);
