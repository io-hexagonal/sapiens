// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { decodeInvitation, encodeInvitation, payloadFromFragment } from "../assets/invitation.js";
import { POLICIES, isWithinPolicy } from "../assets/policy.js";
import { readReport } from "../assets/report.js";
import { documentOfCase, sharedFormatFixture } from "./shared-fixtures.js";

const LEVELS_OF_A_FINDING = ["aiUse", "suspected", "hiddenAssistant"];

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
  const everyPair = POLICIES.flatMap((policy) => LEVELS_OF_A_FINDING.map((level) => `${level} under ${policy}`));
  assert.deepEqual(table.map(({ policy, level }) => `${level} under ${policy}`).sort(), everyPair.sort());
});

test("a case changes the document as specified and leaves the specified one as it was", () => {
  const asSpecified = { version: 1, apps: [{ name: "Helper", finding: null }] };
  const changed = documentOfCase({ set: { "/apps/0/name": "Editor", "/note": "x" }, remove: ["/apps/0/finding"] }, asSpecified);
  assert.deepEqual(changed, { version: 1, apps: [{ name: "Editor" }], note: "x" });
  assert.deepEqual(asSpecified, { version: 1, apps: [{ name: "Helper", finding: null }] });
  assert.throws(() => documentOfCase({ remove: ["/apps/0/score"] }, asSpecified), /no \/apps\/0\/score to remove/);
});
