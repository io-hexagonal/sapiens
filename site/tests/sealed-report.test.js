// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { base64urlToBytes, bytesToBase64url } from "../assets/base64url.js";
import { readReport } from "../assets/report.js";
import { openSealedReport } from "../assets/sealed-report.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const TEXT_OF_THE_REPORT_AS_SPECIFIED = readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url), "utf8");
const REPORT_AS_SPECIFIED = readReport(TEXT_OF_THE_REPORT_AS_SPECIFIED).report;
const { cases, keptKey, sealed, link } = sharedFormatFixture("sealed-report-cases.json");
const sealedByCryptoKit = sharedFormatFixture("sealed-report-by-cryptokit.json");
const EVERY_REFUSAL_OF_A_SEALED_REPORT = ["notSealed", "unknownVersion", "noKey", "otherInvitation", "changed", "invalid"];
const OFFSET_OF_THE_INVITATION_ID = 8;
const OFFSET_AFTER_THE_INVITATION_ID = 24;

function openWith(sealedAsBase64url, keyHeld) {
  return openSealedReport(base64urlToBytes(sealedAsBase64url), () => keyHeld);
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

test("the link of the shared cases carries the sealed report after its #", async () => {
  const { report } = await openWith(link.slice(link.indexOf("#") + 1), keptKey);
  assert.deepEqual(report, REPORT_AS_SPECIFIED);
});

test("the reader is asked for the key of the invitation the sealed report names", async () => {
  const idsAskedFor = [];
  await openSealedReport(base64urlToBytes(sealed), (invitationId) => {
    idsAskedFor.push(invitationId);
    return keptKey;
  });
  assert.deepEqual(idsAskedFor, [REPORT_AS_SPECIFIED.invitation.id]);
});

test("a held key that is not written as a kept key is no key", async () => {
  for (const notAKeptKey of ["", "not a key", keptKey.slice(0, -1), `${keptKey}.AA`, undefined]) {
    assert.equal((await openWith(sealed, notAKeptKey)).refusal.reason, "noKey", String(notAKeptKey));
  }
});

test("a change to any one byte of a sealed report is refused, and nothing of the report is given", async () => {
  const bytes = base64urlToBytes(sealed);
  for (let index = 0; index < bytes.length; index += 1) {
    const changed = bytes.slice();
    changed[index] ^= 0x01;
    const isInTheInvitationId = index >= OFFSET_OF_THE_INVITATION_ID && index < OFFSET_AFTER_THE_INVITATION_ID;
    const keyHeld = isInTheInvitationId ? [bytesToBase64url(changed.subarray(OFFSET_OF_THE_INVITATION_ID, OFFSET_AFTER_THE_INVITATION_ID)), ...keptKey.split(".").slice(1)].join(".") : keptKey;
    const { report, refusal } = await openSealedReport(changed, () => keyHeld);
    assert.equal(report, null, `byte ${index}`);
    assert.notEqual(refusal, null, `byte ${index}`);
  }
});

test("a report that opens and breaks the format is refused with what broke it", async () => {
  const notAReport = cases.find((sealedCase) => sealedCase.case === "sealed around something that is not a report");
  const { refusal } = await openWith(notAReport.sealed, notAReport.keptKey);
  assert.equal(refusal.reason, "invalid");
  assert.ok(refusal.problems.length > 0);
});
