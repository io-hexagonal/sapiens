// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { WHAT_IS_NEVER_READ, whatIsObserved } from "../assets/observation.js";
import { suggestedWording } from "../assets/wording.js";
import { sampleInvitation } from "./samples.js";

const LINK = "https://example.org/join/#PAYLOAD";
const WORDS_SAPIENS_NEVER_USES = /clock in|work session|suspicious|cheat|verified|!/i;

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

test("the wording says where the report goes and that the candidate sees everything sent", () => {
  assert.match(suggestedWording(sampleInvitation(), LINK), /goes to Dana Okafor as the session runs\. You can see everything that is sent/);
});

test("the wording says what to do when the candidate would rather not use it", () => {
  assert.match(suggestedWording(sampleInvitation(), LINK), /If you would rather not use it, reply to this message/);
});

test("the wording stays calm and uses none of the words Sapiens avoids", () => {
  assert.doesNotMatch(suggestedWording(sampleInvitation(), LINK), WORDS_SAPIENS_NEVER_USES);
});

test("which services apps contact is observed only at the full level", () => {
  assert.equal(whatIsObserved("standard").some((line) => line.includes("services")), false);
  assert.equal(whatIsObserved("full").some((line) => line.includes("services")), true);
  assert.equal(whatIsObserved("full").length, whatIsObserved("standard").length + 1);
});
