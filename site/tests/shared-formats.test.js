// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { decodeInvitation, encodeInvitation, payloadFromFragment } from "../assets/invitation.js";
import { OBSERVATION_LEVELS } from "../assets/observation.js";
import { POLICIES, isWithinPolicy } from "../assets/policy.js";
import {
  CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST,
  FINDING_LEVELS_LEAST_SERIOUS_FIRST,
  KINDS_OF_SOFTWARE_DEVICE_STATED,
  USAGES,
  WAYS_A_SESSION_ENDS,
  readReport,
} from "../assets/report.js";
import { documentOfCase, sharedFormatFixture } from "./shared-fixtures.js";

const VALUES_THIS_SITE_HOLDS_OF_EACH_ENUM_OF_THE_CORE = {
  AiFindingLevel: FINDING_LEVELS_LEAST_SERIOUS_FIRST,
  CameraAndMicrophoneLevel: CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST,
  EndedBy: WAYS_A_SESSION_ENDS,
  ObservationLevel: OBSERVATION_LEVELS,
  Policy: POLICIES,
  SoftwareDevices: KINDS_OF_SOFTWARE_DEVICE_STATED,
  Usage: USAGES,
};

function casesJudgedWrongly(casesFile, asSpecifiedFile, isAccepted) {
  const asSpecified = sharedFormatFixture(asSpecifiedFile);
  const cases = sharedFormatFixture(casesFile).filter((one) => one.link === undefined);
  assert.ok(cases.some((one) => one.isAccepted) && cases.some((one) => !one.isAccepted));
  return cases.filter((one) => isAccepted(documentOfCase(one, asSpecified)) !== one.isAccepted).map((one) => one.case);
}

test("every invitation case shared with the core is accepted or refused as the fixture says", () => {
  const isAccepted = (invitation) => decodeInvitation(encodeInvitation(invitation)).invitation !== null;
  assert.deepEqual(casesJudgedWrongly("invitation-cases.json", "invitation.json", isAccepted), []);
});

test("every invitation case shared with the core is refused for the reason the core gives, links included", () => {
  const asSpecified = sharedFormatFixture("invitation.json");
  const payloadOf = (one) => (one.link === undefined ? encodeInvitation(documentOfCase(one, asSpecified)) : payloadFromFragment(new URL(one.link).hash));
  const refusedForAnotherReason = sharedFormatFixture("invitation-cases.json")
    .filter((one) => (decodeInvitation(payloadOf(one)).refusal?.reason ?? undefined) !== one.refusal)
    .map((one) => one.case);
  assert.deepEqual(refusedForAnotherReason, []);
});

test("every report case shared with the core is accepted or refused as the fixture says", () => {
  const isAccepted = (report) => readReport(JSON.stringify(report)).report !== null;
  assert.deepEqual(casesJudgedWrongly("report-cases.json", "report.json", isAccepted), []);
});

test("the policy table shared with the core places every finding as this site places it", () => {
  const table = sharedFormatFixture("policy-table.json");
  for (const { policy, level, isWithinPolicy: placeInTheTable } of table) {
    assert.equal(isWithinPolicy(level, policy), placeInTheTable, `${level} under ${policy}`);
  }
});

test("the policy table shared with the core holds every policy with every level of finding, once", () => {
  const table = sharedFormatFixture("policy-table.json");
  const everyPair = POLICIES.flatMap((policy) => FINDING_LEVELS_LEAST_SERIOUS_FIRST.map((level) => `${level} under ${policy}`));
  assert.deepEqual(table.map(({ policy, level }) => `${level} under ${policy}`).sort(), everyPair.sort());
});

test("every enum of the core this site reads holds the values the core gives it", () => {
  const everyValueOfEachEnumInTheCore = sharedFormatFixture("every-field-a-host-sends-and-reads.json").everyValueOfEachEnum;
  for (const [name, valuesThisSiteHolds] of Object.entries(VALUES_THIS_SITE_HOLDS_OF_EACH_ENUM_OF_THE_CORE)) {
    assert.deepEqual([...valuesThisSiteHolds].sort(), [...(everyValueOfEachEnumInTheCore[name] ?? [])].sort(), name);
  }
});

test("a case changes the document as specified and leaves the specified one as it was", () => {
  const asSpecified = { version: 1, apps: [{ name: "Helper", finding: null }] };
  const changed = documentOfCase({ set: { "/apps/0/name": "Editor", "/note": "x" }, remove: ["/apps/0/finding"] }, asSpecified);
  assert.deepEqual(changed, { version: 1, apps: [{ name: "Editor" }], note: "x" });
  assert.deepEqual(asSpecified, { version: 1, apps: [{ name: "Helper", finding: null }] });
  assert.throws(() => documentOfCase({ remove: ["/apps/0/score"] }, asSpecified), /no \/apps\/0\/score to remove/);
});
