// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { declineAdvice, howTheReportTravels } from "../assets/consent.js";
import { EVIDENCE_IS_NOT_PROOF, NOT_COVERED, NOTHING_FOUND } from "../assets/evidence-wording.js";
import { invitationRefusalInWords } from "../assets/invitation-refusal.js";
import { OBSERVATION_LEVELS, WHAT_IS_NEVER_READ, whatIsObserved } from "../assets/observation.js";
import { POLICIES, policyInWords } from "../assets/policy.js";
import { sharedFormatFixture, sharedWordingFixture } from "./shared-fixtures.js";

const words = sharedWordingFixture("invitation.json");
const invitation = sharedFormatFixture("invitation.json");

test("the wording fixture is for the invitation the format fixtures specify", () => {
  assert.equal(words.forTheInvitationIn, "core/fixtures/formats/invitation.json");
});

test("what is observed at each level and what is never read are the words the app shows", () => {
  assert.deepEqual(Object.fromEntries(OBSERVATION_LEVELS.map((level) => [level, whatIsObserved(level)])), words.whatIsObserved);
  assert.deepEqual(WHAT_IS_NEVER_READ, words.whatIsNeverRead);
});

test("every policy is put in the words the app shows", () => {
  assert.deepEqual(Object.fromEntries(POLICIES.map((policy) => [policy, policyInWords(policy)])), words.policyInWords);
});

test("how the report travels and how to decline are the sentences the app shows", () => {
  assert.equal(howTheReportTravels(invitation), words.howTheReportTravels);
  assert.equal(declineAdvice(invitation), words.declineAdvice);
});

test("every refused link is put in the words the app shows", () => {
  for (const [reason, inWords] of Object.entries(words.linkRefusals)) {
    assert.deepEqual(invitationRefusalInWords({ reason, problems: [] }), inWords, reason);
  }
});

test("the not-proof line and the labels of a quiet app and of what was not covered are the words the app shows", () => {
  assert.deepEqual(
    { notProofLine: EVIDENCE_IS_NOT_PROOF, nothingFound: NOTHING_FOUND, notCovered: NOT_COVERED },
    sharedWordingFixture("evidence.json"),
  );
});
