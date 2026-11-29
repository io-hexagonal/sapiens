// SPDX-License-Identifier: AGPL-3.0-only
import { sharedFormatFixture } from "./shared-fixtures.js";

const INVITATION_AS_SPECIFIED = sharedFormatFixture("invitation.json");
const REPORT_AS_SPECIFIED = sharedFormatFixture("report.json");

export function sampleInvitation(changes = {}) {
  return { ...structuredClone(INVITATION_AS_SPECIFIED), ...changes };
}

export function sampleFinding(changes = {}) {
  return { ...structuredClone(REPORT_AS_SPECIFIED.apps[0].finding), ...changes };
}

export function sampleApp(changes = {}) {
  return { ...structuredClone(REPORT_AS_SPECIFIED.apps[0]), ...changes };
}

export function sampleSession(changes = {}) {
  return { ...structuredClone(REPORT_AS_SPECIFIED.session), ...changes };
}

export const NO_CAMERA_OR_MICROPHONE_LINE = Object.freeze({ cameras: [], soundInputs: [], programsByName: [], finding: null });

export function sampleRehearsal(changes = {}) {
  return sampleReport({ session: sampleSession({ isRehearsal: true }), cameraAndMicrophone: structuredClone(NO_CAMERA_OR_MICROPHONE_LINE), ...changes });
}

export function sampleReport(changes = {}) {
  return { ...structuredClone(REPORT_AS_SPECIFIED), ...changes };
}

export function without(object, field) {
  const copy = { ...object };
  delete copy[field];
  return copy;
}
