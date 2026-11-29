// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { POLICIES, isWithinPolicy, policyInWords, policyWithEmphasis } from "../assets/policy.js";

test("using AI services is outside a policy that does not allow AI tools", () => {
  assert.equal(isWithinPolicy("aiUse", "notAllowed"), false);
});

test("using AI services is within a policy that allows disclosed AI tools", () => {
  assert.equal(isWithinPolicy("aiUse", "allowedIfDisclosed"), true);
});

test("using AI services is within a policy that allows AI tools", () => {
  assert.equal(isWithinPolicy("aiUse", "allowed"), true);
});

test("a finding worth a closer look is outside every policy", () => {
  for (const policy of POLICIES) {
    assert.equal(isWithinPolicy("suspected", policy), false, policy);
  }
});

test("a likely hidden AI assistant is outside every policy", () => {
  for (const policy of POLICIES) {
    assert.equal(isWithinPolicy("hiddenAssistant", policy), false, policy);
  }
});

test("a finding or policy the table does not hold is never within policy", () => {
  assert.equal(isWithinPolicy("aiUse", "anything"), false);
  assert.equal(isWithinPolicy("unknown", "allowed"), false);
});

test("each policy is said in plain words", () => {
  assert.equal(policyInWords("notAllowed"), "AI tools are not allowed.");
  assert.equal(policyInWords("allowedIfDisclosed"), "AI tools are allowed if they are disclosed.");
  assert.equal(policyInWords("allowed"), "AI tools are allowed.");
});

test("the not of a policy that does not allow AI tools is emphasised, and nothing else is", () => {
  assert.deepEqual(policyWithEmphasis("notAllowed"), [
    { text: "AI tools are ", isEmphasised: false },
    { text: "not", isEmphasised: true },
    { text: " allowed.", isEmphasised: false },
  ]);
  assert.deepEqual(policyWithEmphasis("allowedIfDisclosed"), [{ text: "AI tools are allowed if they are disclosed.", isEmphasised: false }]);
  assert.deepEqual(policyWithEmphasis("allowed"), [{ text: "AI tools are allowed.", isEmphasised: false }]);
});

test("a policy with its emphasis reads as the same words as the policy in plain words", () => {
  for (const policy of POLICIES) {
    assert.equal(policyWithEmphasis(policy).map((part) => part.text).join(""), policyInWords(policy), policy);
  }
});
