// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { POLICIES, isWithinPolicy, policyInWords } from "../assets/policy.js";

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
