// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { WHAT_IS_NEVER_READ, whatIsObserved } from "../assets/observation.js";
import { suggestedWording } from "../assets/wording.js";
import { sampleInvitation } from "./samples.js";
import { wordsNeverSaidIn } from "./words-never-said.js";

const LINK = "https://example.org/join/#PAYLOAD";
const WORDS_THE_WORDING_NEVER_USES = /clock in|!/i;

test("the wording names the company, the interview, the interviewer and the link", () => {
  const wording = suggestedWording(sampleInvitation(), LINK);
  for (const expected of ["Northwind", "Senior engineer interview", "Dana Okafor", LINK]) {
    assert.ok(wording.includes(expected), expected);
  }
});

test("the wording says that Sapiens is open source and can be inspected", () => {
  assert.match(suggestedWording(sampleInvitation(), LINK), /open source, so you, or anyone you trust, can inspect/);
});

test("the wording lists what is observed and what is never read", () => {
  const wording = suggestedWording(sampleInvitation(), LINK);
  for (const line of [...whatIsObserved("standard"), ...WHAT_IS_NEVER_READ]) {
    assert.ok(wording.includes(`- ${line}`), line);
  }
});

test("the wording states the policy the interviewer chose", () => {
  assert.match(suggestedWording(sampleInvitation({ policy: "allowedIfDisclosed" }), LINK), /AI tools are allowed if they are disclosed\./);
});

test("the wording says the report is a sealed file the candidate sends themselves, and that nothing is sent while the session runs", () => {
  const wording = suggestedWording(sampleInvitation(), LINK);
  assert.match(wording, /When the session ends, Sapiens saves a report as a file on your computer, sealed so that only Dana Okafor can open it\. You send it yourself, in an email Sapiens drafts for you\./);
  assert.match(wording, /Nothing is sent while the session runs\./);
  assert.doesNotMatch(wording, /as the session runs|while it is sent/);
});

test("the wording says what to do when the candidate would rather not use it", () => {
  assert.match(suggestedWording(sampleInvitation(), LINK), /If you would rather not use it, reply to this message/);
});

test("the wording stays calm and uses none of the words Sapiens avoids", () => {
  const wording = suggestedWording(sampleInvitation(), LINK);
  assert.deepEqual(wordsNeverSaidIn(wording), []);
  assert.doesNotMatch(wording, WORDS_THE_WORDING_NEVER_USES);
});

test("the wording of a full invitation says that the services apps contact are observed", () => {
  assert.match(suggestedWording(sampleInvitation({ level: "full" }), LINK), /- Which services apps contact/);
  assert.doesNotMatch(suggestedWording(sampleInvitation({ level: "standard" }), LINK), /services apps contact/);
});
