// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { readReport } from "../assets/report.js";
import { REFUSAL_OF_A_FILE_NOT_OPENED, asksForTheReadingLink, reportRefusalInWords } from "../assets/report-refusal.js";
import { sampleReport } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const EVERY_REFUSAL_OF_A_PLAIN_REPORT = [
  REFUSAL_OF_A_FILE_NOT_OPENED,
  readReport("not a report").refusal,
  readReport(JSON.stringify(sampleReport({ version: 2 }))).refusal,
  readReport(JSON.stringify(sampleReport({ score: 80 }))).refusal,
];

const REASONS_A_SEALED_REPORT_IS_REFUSED_FOR = [
  ...new Set(
    sharedFormatFixture("sealed-report-cases.json")
      .cases.filter((sealedCase) => !sealedCase.isOpened && sealedCase.refusal !== "notSealed")
      .map((sealedCase) => sealedCase.refusal),
  ),
];

const EVERYTHING_SAID_OF_A_REFUSED_REPORT = [
  ...EVERY_REFUSAL_OF_A_PLAIN_REPORT.map((refusal) => ({ name: refusal.reason, words: reportRefusalInWords(refusal) })),
  ...REASONS_A_SEALED_REPORT_IS_REFUSED_FOR.map((reason) => ({ name: `sealed, ${reason}`, words: reportRefusalInWords({ reason, problems: [] }, true) })),
];

function wordsOfSealed(reason) {
  return reportRefusalInWords({ reason, problems: [] }, true);
}

test("the refusals tried here are one of each reason", () => {
  assert.deepEqual(
    EVERY_REFUSAL_OF_A_PLAIN_REPORT.map((refusal) => refusal.reason),
    ["fileNotOpened", "unreadable", "unknownVersion", "invalid"],
  );
  assert.deepEqual([...REASONS_A_SEALED_REPORT_IS_REFUSED_FOR].sort(), ["changed", "invalid", "noKey", "otherInvitation", "unknownVersion"]);
});

test("every refusal of a report, sealed or plain, says what is wrong and what to do", () => {
  for (const { name, words } of EVERYTHING_SAID_OF_A_REFUSED_REPORT) {
    assert.match(words.whatIsWrong, /\.$/, name);
    assert.match(words.whatToDo, /\.$/, name);
  }
});

test("a file that could not be opened is told apart from one that is not a report", () => {
  assert.equal(reportRefusalInWords(REFUSAL_OF_A_FILE_NOT_OPENED).whatIsWrong, "This file could not be opened.");
  assert.equal(reportRefusalInWords(readReport("not a report").refusal).whatIsWrong, "This is not a Sapiens report.");
});

test("a sealed report with no key in this browser says so, and where the key is", () => {
  const { whatIsWrong, whatToDo } = wordsOfSealed("noKey");
  assert.equal(whatIsWrong, "This browser holds no reading key for the invitation this report names.");
  assert.match(whatToDo, /the browser the invitation was made in/);
  assert.match(whatToDo, /reading link/);
});

test("a sealed report that did not open says it may have been changed, and that this cannot be told from another key", () => {
  const { whatIsWrong, whatToDo } = wordsOfSealed("changed");
  assert.equal(whatIsWrong, "This report did not open.");
  assert.match(whatToDo, /changed after Sapiens sealed it/);
  assert.match(whatToDo, /another key/);
  assert.match(whatToDo, /cannot be told apart/);
  assert.match(whatToDo, /nothing in it is shown/);
});

test("a sealed report made for another invitation says so", () => {
  assert.equal(wordsOfSealed("otherInvitation").whatIsWrong, "This report and the reading key belong to different invitations.");
});

test("a sealed report is refused in other words than a plain one for the reasons the two share", () => {
  for (const reason of ["unknownVersion", "invalid"]) {
    assert.notEqual(wordsOfSealed(reason).whatIsWrong, reportRefusalInWords({ reason, problems: [] }).whatIsWrong, reason);
  }
});

test("the reading link is asked for when another key could open the sealed report, and only then", () => {
  const refusal = (reason) => ({ reason, problems: [] });
  assert.equal(asksForTheReadingLink(refusal("noKey"), true), true);
  assert.equal(asksForTheReadingLink(refusal("otherInvitation"), true), true);
  for (const reason of ["changed", "unknownVersion", "invalid"]) {
    assert.equal(asksForTheReadingLink(refusal(reason), true), false, reason);
  }
  for (const plainRefusal of EVERY_REFUSAL_OF_A_PLAIN_REPORT) {
    assert.equal(asksForTheReadingLink(plainRefusal, false), false, plainRefusal.reason);
  }
});

test("a refused report is said calmly", () => {
  for (const { name, words } of EVERYTHING_SAID_OF_A_REFUSED_REPORT) {
    assert.doesNotMatch(`${words.whatIsWrong} ${words.whatToDo}`, /!|suspicious|cheat|verified|warning|tamper|forge/i, name);
  }
});
