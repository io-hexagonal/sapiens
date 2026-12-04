// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { readReport } from "../assets/report.js";
import { REFUSAL_OF_A_FILE_NOT_OPENED, asksForTheReadingKey, reportRefusalInWords } from "../assets/report-refusal.js";
import { sampleReport } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";
import { wordsNeverSaidIn } from "./words-never-said.js";

const EVERY_REFUSAL_OF_A_PLAIN_REPORT = [
  REFUSAL_OF_A_FILE_NOT_OPENED,
  { reason: "browserCannotRead", problems: [] },
  readReport("not a report").refusal,
  readReport(JSON.stringify(sampleReport({ version: 4 }))).refusal,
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
    ["fileNotOpened", "browserCannotRead", "unreadable", "unknownVersion", "invalid"],
  );
  assert.deepEqual([...REASONS_A_SEALED_REPORT_IS_REFUSED_FOR].sort(), ["changed", "invalid", "invitationChanged", "noKey", "otherInvitation", "unknownVersion"]);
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

test("a browser that cannot open reports is told apart from a file that is no report, and says which browser to use", () => {
  const { whatIsWrong, whatToDo } = reportRefusalInWords({ reason: "browserCannotRead", problems: [] });
  assert.equal(whatIsWrong, "This browser cannot open reports.");
  assert.match(whatToDo, /a current browser/);
  assert.doesNotMatch(whatToDo, /candidate/);
});

test("a sealed report with no key in this browser says so plainly, where the key is, and what it means to have neither", () => {
  const { whatIsWrong, whatToDo, whatIfNothingHelps } = wordsOfSealed("noKey");
  assert.equal(whatIsWrong, "This browser cannot open this report. It does not have the reading key for this invitation.");
  assert.match(whatToDo, /the browser you made the invitation in/);
  assert.match(whatToDo, /the reading key you saved/);
  assert.equal(whatIfNothingHelps, "If you have neither, this report cannot be opened by anyone. Make a new invitation and ask for a new session.");
});

test("only the refusal for no key says what having neither means", () => {
  for (const { name, words } of EVERYTHING_SAID_OF_A_REFUSED_REPORT.filter(({ name }) => name !== "sealed, noKey")) {
    assert.equal(words.whatIfNothingHelps, null, name);
  }
});

test("a sealed report that did not open says what to do, in words an interviewer uses", () => {
  const { whatIsWrong, whatToDo } = wordsOfSealed("changed");
  assert.equal(whatIsWrong, "This report did not open.");
  assert.match(whatToDo, /^It is not as Sapiens sealed it for this invitation, so nothing in it is shown\./);
  assert.match(whatToDo, /changed after it was saved, or it was not made for this invitation/);
  assert.match(whatToDo, /Ask the candidate to send the report file again/);
  assert.doesNotMatch(whatToDo, /sealed to another key|cannot be told apart/);
});

test("a sealed report made for another invitation than the key given says so, and what to give", () => {
  const { whatIsWrong, whatToDo } = wordsOfSealed("otherInvitation");
  assert.equal(whatIsWrong, "This report belongs to another invitation than the reading key you gave.");
  assert.match(whatToDo, /Give the reading key of the invitation this report came from\.$/);
});

test("a report whose invitation is not the one the interviewer made has a refusal of its own, which says what may have been changed", () => {
  const { whatIsWrong, whatToDo } = wordsOfSealed("invitationChanged");
  assert.equal(whatIsWrong, "The invitation in this report is not the one you made.");
  assert.match(whatToDo, /its policy, its level, its times/);
  assert.match(whatToDo, /open the invitation link exactly as you sent it/);
});

test("a plain file that breaks the format says that a report of an earlier Sapiens cannot be read here and that sending it again changes nothing", () => {
  const { whatToDo } = reportRefusalInWords(readReport(JSON.stringify(sampleReport({ score: 80 }))).refusal);
  assert.match(whatToDo, /made by an earlier Sapiens is not sealed and cannot be read here/);
  assert.match(whatToDo, /sending it again changes nothing/);
  assert.match(whatToDo, /needs the current app/);
});

test("no refusal speaks of a link in the mail, because the report travels as a file", () => {
  for (const { name, words } of EVERYTHING_SAID_OF_A_REFUSED_REPORT) {
    assert.doesNotMatch(`${words.whatIsWrong} ${words.whatToDo}`, /link in|cut the link|reading link/, name);
  }
});

test("a sealed report is refused in other words than a plain one for the reasons the two share", () => {
  for (const reason of ["unknownVersion", "invalid"]) {
    assert.notEqual(wordsOfSealed(reason).whatIsWrong, reportRefusalInWords({ reason, problems: [] }).whatIsWrong, reason);
  }
});

test("the reading key is asked for when another key could open the sealed report, which includes one that did not open, and only then", () => {
  const refusal = (reason) => ({ reason, problems: [] });
  for (const reason of ["noKey", "otherInvitation", "changed"]) {
    assert.equal(asksForTheReadingKey(refusal(reason), true), true, reason);
  }
  for (const reason of ["invitationChanged", "unknownVersion", "invalid"]) {
    assert.equal(asksForTheReadingKey(refusal(reason), true), false, reason);
  }
  for (const plainRefusal of EVERY_REFUSAL_OF_A_PLAIN_REPORT) {
    assert.equal(asksForTheReadingKey(plainRefusal, false), false, plainRefusal.reason);
  }
});

test("a refused report is said calmly", () => {
  for (const { name, words } of EVERYTHING_SAID_OF_A_REFUSED_REPORT) {
    const said = `${words.whatIsWrong} ${words.whatToDo}`;
    assert.deepEqual(wordsNeverSaidIn(said), [], name);
    assert.doesNotMatch(said, /!|tamper|forge/i, name);
  }
});
