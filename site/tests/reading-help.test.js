// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { readingHelp } from "../assets/reading-help.js";
import { sampleFinding } from "./samples.js";

function helpFor({ level, isWithinPolicy, policy }) {
  return readingHelp({ appName: "Helper", finding: sampleFinding({ level, isWithinPolicy }), policy });
}

test("AI use outside a policy that does not allow it is said to be outside, if it is what it looks like", () => {
  const help = helpFor({ level: "aiUse", isWithinPolicy: false, policy: "notAllowed" });
  assert.equal(help.comparison, "Your policy does not allow AI tools, so this is outside it if it is what it looks like.");
  assert.equal(help.question, "Ask what Helper is and what it was for.");
});

test("AI use within a policy that allows disclosed tools is to be compared with what was disclosed", () => {
  const help = helpFor({ level: "aiUse", isWithinPolicy: true, policy: "allowedIfDisclosed" });
  assert.match(help.comparison, /within it\. Compare it with what the candidate told you\.$/);
  assert.equal(help.question, "Ask which AI tools were used, and whether Helper was one of them.");
});

test("AI use within a policy that allows AI tools is said to be within it", () => {
  assert.equal(helpFor({ level: "aiUse", isWithinPolicy: true, policy: "allowed" }).comparison, "Your policy allows AI tools, so this is within it.");
});

test("a tool kept out of sight is said to be outside every policy", () => {
  for (const level of ["suspected", "hiddenAssistant"]) {
    for (const policy of ["notAllowed", "allowedIfDisclosed", "allowed"]) {
      assert.match(helpFor({ level, isWithinPolicy: false, policy }).comparison, /never within policy/, `${level} ${policy}`);
    }
  }
});

test("every reading says that a finding is evidence and not proof", () => {
  assert.match(helpFor({ level: "aiUse", isWithinPolicy: true, policy: "allowed" }).limits, /^It is evidence, not proof/);
});
