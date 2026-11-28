// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { readReport } from "../assets/report.js";
import { REFUSAL_OF_A_FILE_NOT_OPENED, reportRefusalInWords } from "../assets/report-refusal.js";
import { sampleReport } from "./samples.js";

const EVERY_REFUSAL_OF_A_REPORT = [
  REFUSAL_OF_A_FILE_NOT_OPENED,
  readReport("not a report").refusal,
  readReport(JSON.stringify(sampleReport({ version: 2 }))).refusal,
  readReport(JSON.stringify(sampleReport({ score: 80 }))).refusal,
];

test("the refusals tried here are one of each reason", () => {
  assert.deepEqual(
    EVERY_REFUSAL_OF_A_REPORT.map((refusal) => refusal.reason),
    ["fileNotOpened", "unreadable", "unknownVersion", "invalid"],
  );
});

test("every refusal of a report says what is wrong and what to do", () => {
  for (const refusal of EVERY_REFUSAL_OF_A_REPORT) {
    const words = reportRefusalInWords(refusal);
    assert.match(words.whatIsWrong, /\.$/, refusal.reason);
    assert.match(words.whatToDo, /\.$/, refusal.reason);
  }
});

test("a file that could not be opened is told apart from one that is not a report", () => {
  assert.equal(reportRefusalInWords(REFUSAL_OF_A_FILE_NOT_OPENED).whatIsWrong, "This file could not be opened.");
  assert.equal(reportRefusalInWords(readReport("not a report").refusal).whatIsWrong, "This file is not a Sapiens report.");
});

test("a refused report is said calmly", () => {
  for (const refusal of EVERY_REFUSAL_OF_A_REPORT) {
    const { whatIsWrong, whatToDo } = reportRefusalInWords(refusal);
    assert.doesNotMatch(`${whatIsWrong} ${whatToDo}`, /!|suspicious|cheat|verified/i, refusal.reason);
  }
});
