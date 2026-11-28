// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { problemsWithInvitation } from "../assets/invitation.js";
import { OBSERVATION_LEVELS, whatIsObserved } from "../assets/observation.js";
import { sampleInvitation } from "./samples.js";

test("the levels of observation are standard and full", () => {
  assert.deepEqual(OBSERVATION_LEVELS, ["standard", "full"]);
});

test("every level an invitation may ask for has its own list of what is observed", () => {
  for (const level of OBSERVATION_LEVELS) {
    assert.deepEqual(problemsWithInvitation(sampleInvitation({ level })), [], level);
    assert.ok(whatIsObserved(level).length > 0, level);
  }
});

test("a level that has no list of what is observed is refused in an invitation", () => {
  assert.equal(whatIsObserved("everything"), undefined);
  assert.deepEqual(problemsWithInvitation(sampleInvitation({ level: "everything" })), ["invitation.level must be one of: standard, full."]);
});

test("which services apps contact is observed only at the full level", () => {
  assert.equal(whatIsObserved("standard").some((line) => line.includes("services")), false);
  assert.equal(whatIsObserved("full").some((line) => line.includes("services")), true);
  assert.equal(whatIsObserved("full").length, whatIsObserved("standard").length + 1);
});
