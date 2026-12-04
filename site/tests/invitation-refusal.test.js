// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { decodeInvitation, encodeInvitation } from "../assets/invitation.js";
import { invitationRefusalInWords } from "../assets/invitation-refusal.js";
import { sampleInvitation } from "./samples.js";

const EVERY_REFUSAL_OF_AN_INVITATION = [
  decodeInvitation("").refusal,
  decodeInvitation("not a payload").refusal,
  decodeInvitation(encodeInvitation(sampleInvitation({ version: 2 }))).refusal,
  decodeInvitation(encodeInvitation(sampleInvitation({ minutes: 4 }))).refusal,
  { reason: "browserCannotRead", problems: [] },
];

test("the refusals tried here are one of each reason", () => {
  assert.deepEqual(
    EVERY_REFUSAL_OF_AN_INVITATION.map((refusal) => refusal.reason),
    ["missing", "unreadable", "unknownVersion", "invalid", "browserCannotRead"],
  );
});

test("every refusal of an invitation says what is wrong and what to do", () => {
  for (const refusal of EVERY_REFUSAL_OF_AN_INVITATION) {
    const words = invitationRefusalInWords(refusal);
    assert.match(words.whatIsWrong, /\.$/, refusal.reason);
    assert.match(words.whatToDo, /\.$/, refusal.reason);
  }
});

test("a link that lost its invitation is to be opened whole, and a refused invitation is to be made again", () => {
  const whatToDo = EVERY_REFUSAL_OF_AN_INVITATION.map((refusal) => invitationRefusalInWords(refusal).whatToDo);
  assert.match(whatToDo[0], /^Open the whole link/);
  assert.equal(whatToDo[1], whatToDo[0]);
  assert.match(whatToDo[2], /make a new invitation/);
  assert.equal(whatToDo[3], whatToDo[2]);
  assert.equal(whatToDo[4], "Open the same link in a current browser.");
});

test("a refused invitation tells the candidate nothing about the format", () => {
  for (const refusal of EVERY_REFUSAL_OF_AN_INVITATION) {
    const { whatIsWrong, whatToDo } = invitationRefusalInWords(refusal);
    assert.doesNotMatch(`${whatIsWrong} ${whatToDo}`, /!|JSON|base64|minutes/i, refusal.reason);
  }
});
