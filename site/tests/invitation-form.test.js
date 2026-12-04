// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { problemsWithInvitation } from "../assets/invitation.js";
import { invitationFromAnswers } from "../assets/invitation-form.js";
import { sampleInvitation } from "./samples.js";

const REPORT_KEY = sampleInvitation().reportKey;

function answers(changes = {}) {
  return {
    interviewer: "Dana Okafor",
    email: "dana.okafor@northwind.example",
    company: "Northwind",
    title: "Senior engineer interview",
    date: "2026-12-04",
    time: "10:00",
    minutes: "45",
    policy: "notAllowed",
    level: "standard",
    ...changes,
  };
}

function restoreTimeZone(timeZone) {
  if (timeZone === undefined) {
    delete process.env.TZ;
  } else {
    process.env.TZ = timeZone;
  }
}

function problemsWith(changes) {
  const { invitation, problems } = invitationFromAnswers(answers(changes), REPORT_KEY);
  assert.equal(invitation, null);
  return problems;
}

test("complete answers make an invitation that follows the format", () => {
  const { invitation, problems } = invitationFromAnswers(answers({ company: "  Northwind  ", email: " dana.okafor@northwind.example " }), REPORT_KEY);
  assert.deepEqual(problems, []);
  assert.deepEqual(problemsWithInvitation(invitation), []);
  assert.equal(invitation.company, "Northwind");
  assert.equal(invitation.interviewerEmail, "dana.okafor@northwind.example");
  assert.equal(invitation.reportKey, REPORT_KEY);
  assert.equal(invitation.minutes, 45);
  assert.equal(invitation.startsAt, new Date("2026-12-04T10:00").toISOString().replace(".000Z", "Z"));
});

test("no logo, or an empty answer for it, makes an invitation with a null logo", () => {
  assert.equal(invitationFromAnswers(answers(), REPORT_KEY).invitation.logo, null);
  assert.equal(invitationFromAnswers(answers({ logo: "" }), REPORT_KEY).invitation.logo, null);
});

test("a logo made in the browser is carried as it was made, and one that breaks the format is a problem", () => {
  const logo = "data:image/webp;base64,UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==";
  assert.equal(invitationFromAnswers(answers({ logo }), REPORT_KEY).invitation.logo, logo);
  assert.deepEqual(problemsWith({ logo: "data:image/gif;base64,R0lGODlh" }), [
    { answers: ["logo"], message: "Company logo could not be used. Choose another image, or remove it." },
  ]);
});

test("a name of spaces only is a problem said with the label of its answer", () => {
  assert.deepEqual(problemsWith({ company: "   " }), [{ answers: ["company"], message: "Company needs 1 to 120 characters." }]);
  assert.deepEqual(problemsWith({ interviewer: " " }), [{ answers: ["interviewer"], message: "Your name needs 1 to 120 characters." }]);
  assert.deepEqual(problemsWith({ title: "" }), [{ answers: ["title"], message: "Interview needs 1 to 120 characters." }]);
});

test("an email that is not an address a report can be sent to is a problem with that answer", () => {
  const problem = { answers: ["email"], message: "Your email needs an address the report can be sent to, written like name@company.com." };
  for (const email of ["", "Dana Okafor", "dana@northwind", "dana okafor@northwind.example", "dana@northwind.example, ola@northwind.example"]) {
    assert.deepEqual(problemsWith({ email }), [problem], email);
  }
});

test("without a key to seal the report to, no invitation is made, and the problem is with no answer", () => {
  const { invitation, problems } = invitationFromAnswers(answers(), undefined);
  assert.equal(invitation, null);
  assert.deepEqual(problems, [{ answers: [], message: "This browser could not make the key that seals the report. Try again, or use another browser." }]);
});

test("a length outside 5 to 480 minutes, or not a whole number, is a problem", () => {
  const problem = { answers: ["minutes"], message: "Length in minutes needs a whole number from 5 to 480." };
  for (const minutes of ["4", "481", "45.5", "", "forty"]) {
    assert.deepEqual(problemsWith({ minutes }), [problem], minutes);
  }
});

test("a day or a time that does not exist is a problem with both answers", () => {
  const problem = { answers: ["date", "time"], message: "Date and start time need a day and a time that exist." };
  assert.deepEqual(problemsWith({ date: "" }), [problem]);
  assert.deepEqual(problemsWith({ time: "25:00" }), [problem]);
  assert.deepEqual(problemsWith({ date: "+275760-12-04" }), [problem]);
});

test("a day the month does not have is a problem, and is not moved into the next month", () => {
  const problem = { answers: ["date", "time"], message: "Date and start time need a day and a time that exist." };
  assert.deepEqual(problemsWith({ date: "2026-02-30" }), [problem]);
  assert.deepEqual(problemsWith({ date: "2027-02-29" }), [problem]);
  assert.equal(invitationFromAnswers(answers({ date: "2028-02-29" }), REPORT_KEY).invitation.startsAt.slice(5, 10), "02-29");
});

test("a time the clocks skip on the chosen day is a problem, and is not moved by an hour", () => {
  const timeZoneOfTheTests = process.env.TZ;
  process.env.TZ = "America/New_York";
  try {
    const problem = { answers: ["date", "time"], message: "Date and start time need a day and a time that exist." };
    assert.deepEqual(problemsWith({ date: "2027-03-14", time: "02:30" }), [problem]);
    assert.equal(invitationFromAnswers(answers({ date: "2027-03-14", time: "01:30" }), REPORT_KEY).invitation.startsAt, "2027-03-14T06:30:00Z");
    assert.equal(invitationFromAnswers(answers({ date: "2027-03-14", time: "03:30" }), REPORT_KEY).invitation.startsAt, "2027-03-14T07:30:00Z");
  } finally {
    restoreTimeZone(timeZoneOfTheTests);
  }
});

test("a time the clocks repeat on the chosen day is taken as the first of the two", () => {
  const timeZoneOfTheTests = process.env.TZ;
  process.env.TZ = "America/New_York";
  try {
    assert.equal(invitationFromAnswers(answers({ date: "2027-11-07", time: "01:30" }), REPORT_KEY).invitation.startsAt, "2027-11-07T05:30:00Z");
  } finally {
    restoreTimeZone(timeZoneOfTheTests);
  }
});

test("a policy that was not chosen is a problem, because there is no default", () => {
  assert.deepEqual(problemsWith({ policy: undefined }), [{ answers: ["policy"], message: "Choose whether the candidate may use AI tools." }]);
});

test("a level that was not chosen is a problem", () => {
  assert.deepEqual(problemsWith({ level: undefined }), [{ answers: ["level"], message: "Choose how much Sapiens should see." }]);
});

test("every problem is said, in the order of the format, and none is a field path", () => {
  const problems = problemsWith({ company: " ", minutes: "4" });
  assert.deepEqual(problems.map((problem) => problem.answers[0]), ["company", "minutes"]);
  for (const problem of problems) {
    assert.doesNotMatch(problem.message, /invitation\.|must be/);
  }
});
