// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { base64urlToBytes, bytesToBase64url } from "../assets/base64url.js";
import { digestOfInvitation } from "../assets/reading-key.js";
import { readReport } from "../assets/report.js";
import { openSealedReport } from "../assets/sealed-report.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const TEXT_OF_THE_REPORT_AS_SPECIFIED = readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url), "utf8");
const REPORT_AS_SPECIFIED = readReport(TEXT_OF_THE_REPORT_AS_SPECIFIED).report;
const { cases, keptKey, sealed } = sharedFormatFixture("sealed-report-cases.json");
const sealedByCryptoKit = sharedFormatFixture("sealed-report-by-cryptokit.json");
const EVERY_REFUSAL_OF_A_SEALED_REPORT = ["notSealed", "unknownVersion", "noKey", "otherInvitation", "changed", "invalid", "invitationChanged"];
const BYTE_COUNT_OF_THE_CLEAR_PART = 89;
const BYTE_COUNT_OF_A_BUCKET = 16_384;
const BYTE_COUNT_OF_THE_TAG = 16;
const BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END = 400;
const BYTES_BETWEEN_THE_ONES_CHANGED_IN_THE_MIDDLE = 61;
const OFFSET_OF_THE_INVITATION_ID = 8;
const OFFSET_AFTER_THE_INVITATION_ID = 24;

function openWith(sealedAsBase64url, ...keysHeld) {
  return openSealedReport(base64urlToBytes(sealedAsBase64url), () => keysHeld.filter((keyHeld) => keyHeld !== null));
}

function keptKeyWith(changes) {
  const [invitationId, readingKey, reportKey, invitationDigest] = keptKey.split(".");
  return Object.values({ invitationId, readingKey, reportKey, invitationDigest, ...changes }).join(".");
}

function caseNamed(name) {
  return cases.find((sealedCase) => sealedCase.case === name);
}

test("the shared cases open one report and refuse for every reason a sealed report is refused", () => {
  assert.ok(cases.some((sealedCase) => sealedCase.isOpened));
  const refusalsTried = new Set(cases.filter((sealedCase) => !sealedCase.isOpened).map((sealedCase) => sealedCase.refusal));
  assert.deepEqual([...refusalsTried].sort(), [...EVERY_REFUSAL_OF_A_SEALED_REPORT].sort());
});

test("every shared case opens to the report as specified, or is refused for the reason the case gives", async () => {
  for (const sealedCase of cases) {
    const { report, refusal } = await openWith(sealedCase.sealed, sealedCase.keptKey);
    if (sealedCase.isOpened) {
      assert.equal(refusal, null, sealedCase.case);
      assert.deepEqual(report, REPORT_AS_SPECIFIED, sealedCase.case);
    } else {
      assert.equal(report, null, sealedCase.case);
      assert.equal(refusal.reason, sealedCase.refusal, sealedCase.case);
    }
  }
});

test("the report sealed by CryptoKit and packed by Foundation opens to the report as specified", async () => {
  const { report, refusal } = await openWith(sealedByCryptoKit.sealed, sealedByCryptoKit.keptKey);
  assert.equal(refusal, null);
  assert.deepEqual(report, REPORT_AS_SPECIFIED);
});

test("the reader is asked for the keys of the invitation the sealed report names", async () => {
  const idsAskedFor = [];
  await openSealedReport(base64urlToBytes(sealed), (invitationId) => {
    idsAskedFor.push(invitationId);
    return [keptKey];
  });
  assert.deepEqual(idsAskedFor, [REPORT_AS_SPECIFIED.invitation.id]);
});

test("a sealed report is as long as its clear part, one bucket and a tag, whether it holds a finding or the invitation was edited", () => {
  const sealedWhole = cases.filter((sealedCase) => sealedCase.isOpened || sealedCase.refusal === "invitationChanged");
  assert.ok(sealedWhole.length > 4);
  const lengths = sealedWhole.map((sealedCase) => base64urlToBytes(sealedCase.sealed).length);
  assert.deepEqual([...new Set(lengths)], [BYTE_COUNT_OF_THE_CLEAR_PART + BYTE_COUNT_OF_A_BUCKET + BYTE_COUNT_OF_THE_TAG]);
});

test("with two keys held for one invitation, the report opens with whichever one it was sealed to, and says which", async () => {
  const another = caseNamed("another key held under the same invitation").keptKey;
  for (const keysHeld of [[another, keptKey], [keptKey, another]]) {
    const opening = await openWith(sealed, ...keysHeld);
    assert.equal(opening.refusal, null);
    assert.equal(opening.keptKey, keptKey);
  }
  assert.equal((await openWith(sealed, another)).refusal.reason, "changed");
});

test("a key held for another invitation beside the right one does not stand in the way", async () => {
  const ofAnotherInvitation = caseNamed("a key held for another invitation").keptKey;
  assert.equal((await openWith(sealed, ofAnotherInvitation, keptKey)).refusal, null);
  assert.equal((await openWith(sealed, ofAnotherInvitation)).refusal.reason, "otherInvitation");
});

test("a report run under an invitation edited after it was made is refused, whichever part was edited, though it is sealed to the right key", async () => {
  const edited = cases.filter((sealedCase) => sealedCase.case.startsWith("sealed under the invitation with its"));
  assert.deepEqual(edited.map((sealedCase) => sealedCase.case.split(" ")[6]).sort(), ["level", "minutes", "policy", "start"]);
  for (const sealedCase of edited) {
    const { report, refusal } = await openWith(sealedCase.sealed, sealedCase.keptKey);
    assert.equal(report, null, sealedCase.case);
    assert.equal(refusal.reason, "invitationChanged", sealedCase.case);
  }
});

test("the same edited report opens for a key whose digest is of the edited invitation, so it is the digest that refuses it", async () => {
  const editedInvitation = { ...REPORT_AS_SPECIFIED.invitation, policy: "allowed" };
  const keyMadeWithTheEditedInvitation = keptKeyWith({ invitationDigest: await digestOfInvitation(editedInvitation) });
  const edited = caseNamed("sealed under the invitation with its policy changed to allow AI tools");
  const { report, refusal } = await openWith(edited.sealed, keyMadeWithTheEditedInvitation);
  assert.equal(refusal, null);
  assert.equal(report.invitation.policy, "allowed");
  assert.equal((await openWith(sealed, keyMadeWithTheEditedInvitation)).refusal.reason, "invitationChanged");
});

test("a held key that is not written as a kept key is no key", async () => {
  for (const notAKeptKey of ["", "not a key", keptKey.slice(0, -1), `${keptKey}.AA`, keptKey.split(".").slice(0, 3).join("."), undefined]) {
    assert.equal((await openWith(sealed, notAKeptKey)).refusal.reason, "noKey", String(notAKeptKey));
  }
});

test("a change to any one byte of the clear part, the start of the report or its end is refused, and so is one in every stretch between", async () => {
  const bytes = base64urlToBytes(sealed);
  const isNearAnEnd = (index) => index < BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END || index >= bytes.length - BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END;
  const placesChanged = Array.from(bytes.keys()).filter((index) => isNearAnEnd(index) || index % BYTES_BETWEEN_THE_ONES_CHANGED_IN_THE_MIDDLE === 0);
  assert.ok(placesChanged.length > 2 * BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END);
  for (const index of placesChanged) {
    const changed = bytes.slice();
    changed[index] ^= 0x01;
    const isInTheInvitationId = index >= OFFSET_OF_THE_INVITATION_ID && index < OFFSET_AFTER_THE_INVITATION_ID;
    const keyHeld = isInTheInvitationId ? keptKeyWith({ invitationId: bytesToBase64url(changed.subarray(OFFSET_OF_THE_INVITATION_ID, OFFSET_AFTER_THE_INVITATION_ID)) }) : keptKey;
    const { report, refusal } = await openSealedReport(changed, () => [keyHeld]);
    assert.equal(report, null, `byte ${index}`);
    assert.notEqual(refusal, null, `byte ${index}`);
  }
});

test("each way a sealed report can be padded wrongly is refused as not a report this page reads", async () => {
  const wronglyPadded = ["sealed without being padded", "padded with a byte that is not zero", "stating a longer report than was sealed", "padded by one bucket more than the report needs"];
  for (const name of wronglyPadded) {
    const { refusal } = await openWith(caseNamed(name).sealed, keptKey);
    assert.equal(refusal.reason, "invalid", name);
    assert.match(refusal.problems[0], /not padded/, name);
  }
});

test("a report that opens and breaks the format is refused with what broke it", async () => {
  const notAReport = caseNamed("sealed around something that is not a report");
  const { refusal } = await openWith(notAReport.sealed, notAReport.keptKey);
  assert.equal(refusal.reason, "invalid");
  assert.ok(refusal.problems.length > 0);
});
