// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { MOST_ICON_BYTES } from "../assets/app-icon.js";
import { POLICIES } from "../assets/policy.js";
import {
  CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST,
  KINDS_OF_SOFTWARE_DEVICE_STATED,
  cameraAndMicrophoneFindingOf,
  cameraAndMicrophoneOf,
  problemsWithReport,
  readReport,
} from "../assets/report.js";
import { NO_CAMERA_OR_MICROPHONE_LINE, sampleApp, sampleFinding, sampleInvitation, sampleRehearsal, sampleReport, sampleSession, without } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";
import { WEBP_OF_ONE_PIXEL, pngOfByteCount } from "./small-images.js";

function isRefused(report) {
  return problemsWithReport(report).length > 0;
}

function reportWithApp(changes) {
  return sampleReport({ apps: [sampleApp(changes)] });
}

function reportWithFinding(changes) {
  return reportWithApp({ finding: sampleFinding(changes) });
}

function reportWithSession(changes) {
  return sampleReport({ session: sampleSession(changes) });
}

const VALUES_THAT_ARE_NOT_A_COUNT_OF_SECONDS = [-1, 1.5, "60", null, Number.MAX_SAFE_INTEGER + 1];
const MOST_IN_UNSIGNED_32_BITS = 4294967295;

test("the report in the specification is accepted", () => {
  assert.deepEqual(problemsWithReport(sampleReport()), []);
});

test("an empty session with nothing seen is accepted", () => {
  assert.deepEqual(problemsWithReport(sampleReport({ notCovered: [], apps: [], timeline: [] })), []);
});

test("something that is not an object is refused", () => {
  for (const value of [null, [], "report", 1]) {
    assert.deepEqual(problemsWithReport(value), ["report must be an object."]);
  }
});

test("each field of the report is required", () => {
  for (const field of ["version", "invitation", "session", "notCovered", "apps", "cameraAndMicrophone", "partsOfTheOperatingSystemLeftOut", "timeline"]) {
    assert.deepEqual(problemsWithReport(without(sampleReport(), field)), [`report.${field} is missing.`]);
  }
});

test("a field the report format does not know is refused", () => {
  assert.deepEqual(problemsWithReport(sampleReport({ score: 80 })), ["report.score is not a field this version knows."]);
});

test("the version must be the number 1, 2 or 3", () => {
  assert.ok(isRefused(sampleReport({ version: 4 })));
  assert.ok(isRefused(sampleReport({ version: 0 })));
  assert.ok(isRefused(sampleReport({ version: "3" })));
  assert.ok(isRefused(without(sampleReport({ version: "1" }), "cameraAndMicrophone")));
});

test("a report of version 1 is accepted as it was written, with no camera and microphone part", () => {
  const reportOfVersionOne = sharedFormatFixture("report-version-1.json");
  assert.equal(reportOfVersionOne.version, 1);
  assert.deepEqual(problemsWithReport(reportOfVersionOne), []);
  assert.deepEqual(readReport(JSON.stringify(reportOfVersionOne)), { report: reportOfVersionOne, refusal: null });
  assert.equal(cameraAndMicrophoneOf(reportOfVersionOne), null);
});

test("the report of version 1 is the one of version 2 without its camera and microphone part", () => {
  assert.deepEqual(without(sharedFormatFixture("report-version-2.json"), "cameraAndMicrophone"), { ...sharedFormatFixture("report-version-1.json"), version: 2 });
});

test("the report of version 2 is the one of version 3 without the finding of its camera and microphone part", () => {
  const reportOfVersionThree = sampleReport();
  assert.equal(reportOfVersionThree.version, 3);
  assert.deepEqual(
    { ...reportOfVersionThree, version: 2, cameraAndMicrophone: without(reportOfVersionThree.cameraAndMicrophone, "finding") },
    sharedFormatFixture("report-version-2.json"),
  );
});

test("a report of version 2 is accepted as it was written, with its camera and microphone part and no finding", () => {
  const reportOfVersionTwo = sharedFormatFixture("report-version-2.json");
  assert.deepEqual(problemsWithReport(reportOfVersionTwo), []);
  assert.deepEqual(readReport(JSON.stringify(reportOfVersionTwo)), { report: reportOfVersionTwo, refusal: null });
  assert.deepEqual(cameraAndMicrophoneOf(reportOfVersionTwo), reportOfVersionTwo.cameraAndMicrophone);
  assert.equal(cameraAndMicrophoneFindingOf(reportOfVersionTwo), null);
});

test("a report of version 2 is refused the finding of its camera and microphone part, even a null one", () => {
  const reportOfVersionTwo = sharedFormatFixture("report-version-2.json");
  for (const finding of [null, sampleReport().cameraAndMicrophone.finding]) {
    assert.deepEqual(problemsWithReport({ ...reportOfVersionTwo, cameraAndMicrophone: { ...reportOfVersionTwo.cameraAndMicrophone, finding } }), [
      "report.cameraAndMicrophone.finding is not a field this version knows.",
    ]);
  }
});

test("a report of version 3 states the finding of its camera and microphone part, which may be null", () => {
  const { cameraAndMicrophone } = sampleReport();
  assert.deepEqual(problemsWithReport(sampleReport({ cameraAndMicrophone: without(cameraAndMicrophone, "finding") })), [
    "report.cameraAndMicrophone.finding is missing.",
  ]);
  assert.deepEqual(problemsWithReport(sampleReport({ cameraAndMicrophone: { ...cameraAndMicrophone, finding: null } })), []);
  assert.equal(cameraAndMicrophoneFindingOf(sampleReport({ cameraAndMicrophone: { ...cameraAndMicrophone, finding: null } })), null);
  assert.deepEqual(cameraAndMicrophoneFindingOf(sampleReport()), { level: "softwareDeviceUse", label: "Software device in use", softwareDevices: "microphone" });
});

test("the finding of the camera and microphone part is a level, its label and the software devices stated, and nothing more", () => {
  const withFinding = (finding) => sampleReport({ cameraAndMicrophone: { ...sampleReport().cameraAndMicrophone, finding } });
  const finding = sampleReport().cameraAndMicrophone.finding;
  assert.deepEqual(CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST, ["softwareDeviceUse", "suspected", "alteredCameraOrVoice"]);
  for (const level of CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST) {
    for (const softwareDevices of KINDS_OF_SOFTWARE_DEVICE_STATED) {
      assert.deepEqual(problemsWithReport(withFinding({ ...finding, level, softwareDevices })), [], `${level} ${softwareDevices}`);
    }
  }
  assert.deepEqual(problemsWithReport(withFinding({ ...finding, level: "hiddenAssistant" })), [
    "report.cameraAndMicrophone.finding.level must be one of: softwareDeviceUse, suspected, alteredCameraOrVoice.",
  ]);
  assert.deepEqual(problemsWithReport(withFinding({ ...finding, softwareDevices: "speaker" })), [
    "report.cameraAndMicrophone.finding.softwareDevices must be one of: camera, microphone, cameraAndMicrophone.",
  ]);
  assert.deepEqual(problemsWithReport(withFinding({ ...finding, label: 3 })), ["report.cameraAndMicrophone.finding.label must be text."]);
  for (const field of ["level", "label", "softwareDevices"]) {
    assert.deepEqual(problemsWithReport(withFinding(without(finding, field))), [`report.cameraAndMicrophone.finding.${field} is missing.`]);
  }
  assert.deepEqual(problemsWithReport(withFinding({ ...finding, score: 80 })), ["report.cameraAndMicrophone.finding.score is not a field this version knows."]);
  assert.deepEqual(problemsWithReport(withFinding("Worth a closer look")), ["report.cameraAndMicrophone.finding must be an object."]);
});

test("a report of version 1 is refused a camera and microphone part, which that version does not know", () => {
  assert.deepEqual(problemsWithReport(sampleReport({ version: 1 })), ["report.cameraAndMicrophone is not a field this version knows."]);
});

test("a report of version 3 states its camera and microphone part, which may hold nothing", () => {
  assert.deepEqual(problemsWithReport(without(sampleReport(), "cameraAndMicrophone")), ["report.cameraAndMicrophone is missing."]);
  assert.deepEqual(problemsWithReport(sampleReport({ cameraAndMicrophone: null })), ["report.cameraAndMicrophone must be an object."]);
  assert.deepEqual(problemsWithReport(sampleReport({ cameraAndMicrophone: NO_CAMERA_OR_MICROPHONE_LINE })), []);
  assert.deepEqual(cameraAndMicrophoneOf(sampleReport()), sampleReport().cameraAndMicrophone);
});

test("each field of the camera and microphone part is required and no other is known", () => {
  const withPart = (changes) => sampleReport({ cameraAndMicrophone: { ...sampleReport().cameraAndMicrophone, ...changes } });
  const line = { seen: "The built-in camera was on", measure: "30m 58s", note: null };
  assert.deepEqual(
    problemsWithReport(withPart({ cameras: [line], soundInputs: [{ app: "Meeting", lines: [line] }], programsByName: [{ app: "Voicemod", lines: [line] }] })),
    [],
  );
  for (const field of ["cameras", "soundInputs", "programsByName"]) {
    assert.deepEqual(problemsWithReport(sampleReport({ cameraAndMicrophone: without(sampleReport().cameraAndMicrophone, field) })), [
      `report.cameraAndMicrophone.${field} is missing.`,
    ]);
  }
  assert.deepEqual(problemsWithReport(withPart({ screens: [] })), ["report.cameraAndMicrophone.screens is not a field this version knows."]);
  for (const field of ["seen", "measure", "note"]) {
    assert.deepEqual(problemsWithReport(withPart({ cameras: [without(line, field)] })), [`report.cameraAndMicrophone.cameras[0].${field} is missing.`]);
    assert.deepEqual(problemsWithReport(withPart({ soundInputs: [{ app: "Meeting", lines: [without(line, field)] }] })), [
      `report.cameraAndMicrophone.soundInputs[0].lines[0].${field} is missing.`,
    ]);
  }
  assert.deepEqual(problemsWithReport(withPart({ cameras: [{ ...line, frames: 3 }] })), ["report.cameraAndMicrophone.cameras[0].frames is not a field this version knows."]);
  assert.deepEqual(problemsWithReport(withPart({ cameras: [{ ...line, measure: 1858 }] })), ["report.cameraAndMicrophone.cameras[0].measure must be text."]);
  assert.deepEqual(problemsWithReport(withPart({ soundInputs: [{ lines: [] }] })), ["report.cameraAndMicrophone.soundInputs[0].app is missing."]);
  assert.deepEqual(problemsWithReport(withPart({ soundInputs: [{ app: "Meeting" }] })), ["report.cameraAndMicrophone.soundInputs[0].lines is missing."]);
  assert.deepEqual(problemsWithReport(withPart({ programsByName: [{ app: "Voicemod" }] })), ["report.cameraAndMicrophone.programsByName[0].lines is missing."]);
  assert.deepEqual(problemsWithReport(withPart({ programsByName: [{ app: "Voicemod", lines: [{ ...line, heard: 1 }] }] })), [
    "report.cameraAndMicrophone.programsByName[0].lines[0].heard is not a field this version knows.",
  ]);
});

test("a rehearsal that carries a camera line, a sound input, a program by name or a finding is refused", () => {
  const refusal = [
    "report.cameraAndMicrophone must have no camera line, no sound input, no program by name and no finding, because the report of a rehearsal carries none.",
  ];
  const { cameras, soundInputs } = sampleReport().cameraAndMicrophone;
  assert.deepEqual(problemsWithReport(sampleRehearsal({ apps: [], cameraAndMicrophone: { cameras, soundInputs: [], programsByName: [], finding: null } })), refusal);
  assert.deepEqual(problemsWithReport(sampleRehearsal({ apps: [], cameraAndMicrophone: { cameras: [], soundInputs, programsByName: [], finding: null } })), refusal);
  const programsByName = [{ app: "Voicemod", lines: soundInputs[0].lines }];
  assert.deepEqual(problemsWithReport(sampleRehearsal({ apps: [], cameraAndMicrophone: { cameras: [], soundInputs: [], programsByName, finding: null } })), refusal);
  const { finding } = sampleReport().cameraAndMicrophone;
  assert.deepEqual(problemsWithReport(sampleRehearsal({ apps: [], cameraAndMicrophone: { cameras: [], soundInputs: [], programsByName: [], finding } })), refusal);
  assert.deepEqual(problemsWithReport(sampleRehearsal({ apps: [] })), []);
  const reportOfVersionTwo = sharedFormatFixture("report-version-2.json");
  assert.deepEqual(problemsWithReport({ ...reportOfVersionTwo, session: { ...reportOfVersionTwo.session, isRehearsal: true }, apps: [] }), refusal);
});

test("a rehearsal with no invitation is accepted", () => {
  const rehearsal = sampleRehearsal({ invitation: null, apps: [] });
  assert.deepEqual(problemsWithReport(rehearsal), []);
});

test("a rehearsal that ran under an invitation is accepted when it carries no finding", () => {
  assert.deepEqual(problemsWithReport(sampleRehearsal({ apps: [sampleApp({ finding: null, icon: null })] })), []);
});

test("a session that was not a rehearsal is refused when it has no invitation", () => {
  assert.deepEqual(problemsWithReport(sampleReport({ invitation: null, apps: [] })), [
    "report.invitation must be an invitation, because only a rehearsal runs without one.",
  ]);
});

test("the invitation inside a report is held to the invitation format", () => {
  assert.deepEqual(problemsWithReport(sampleReport({ invitation: sampleInvitation({ minutes: 4 }) })), [
    "report.invitation.minutes must be a whole number from 5 to 480.",
  ]);
  assert.ok(isRefused(sampleReport({ invitation: sampleInvitation({ extra: 1 }) })));
  assert.ok(isRefused(sampleReport({ invitation: without(sampleInvitation(), "policy") })));
  assert.ok(isRefused(sampleReport({ invitation: "q3J8m0Yw2bq1sVfXkT9cUA" })));
});

test("each field of the session is required and no other is known", () => {
  for (const field of ["startedAt", "endedAt", "endedBy", "isRehearsal", "secondsCovered"]) {
    assert.deepEqual(problemsWithReport(sampleReport({ session: without(sampleSession(), field) })), [
      `report.session.${field} is missing.`,
    ]);
  }
  assert.ok(isRefused(reportWithSession({ candidate: "Sam" })));
  assert.ok(isRefused(sampleReport({ session: null })));
});

test("the start and end of a session are times in UTC", () => {
  for (const field of ["startedAt", "endedAt"]) {
    assert.ok(isRefused(reportWithSession({ [field]: "2026-12-04T10:02:11" })), field);
    assert.ok(isRefused(reportWithSession({ [field]: "2026-02-30T10:02:11Z" })), field);
    assert.ok(isRefused(reportWithSession({ [field]: 0 })), field);
  }
});

test("a session ended on schedule or by the candidate", () => {
  assert.ok(!isRefused(reportWithSession({ endedBy: "schedule" })));
  assert.ok(!isRefused(reportWithSession({ endedBy: "candidate" })));
  assert.ok(isRefused(reportWithSession({ endedBy: "interviewer" })));
});

test("whether a session was a rehearsal is true or false", () => {
  assert.ok(!isRefused(sampleRehearsal({ apps: [] })));
  assert.ok(isRefused(reportWithSession({ isRehearsal: "false" })));
  assert.ok(isRefused(reportWithSession({ isRehearsal: 0 })));
});

test("the seconds covered are a whole number, 0 or more", () => {
  assert.ok(!isRefused(reportWithSession({ secondsCovered: 0 })));
  for (const value of VALUES_THAT_ARE_NOT_A_COUNT_OF_SECONDS) {
    assert.ok(isRefused(reportWithSession({ secondsCovered: value })), String(value));
  }
});

test("what was not covered is a list of a name and a sentence", () => {
  assert.ok(isRefused(sampleReport({ notCovered: null })));
  assert.ok(isRefused(sampleReport({ notCovered: {} })));
  assert.ok(isRefused(sampleReport({ notCovered: ["A second display"] })));
  assert.ok(isRefused(sampleReport({ notCovered: [{ what: "A second display" }] })));
  assert.ok(isRefused(sampleReport({ notCovered: [{ what: "A second display", detail: null }] })));
  assert.ok(isRefused(sampleReport({ notCovered: [{ what: 2, detail: "Connected." }] })));
  assert.deepEqual(problemsWithReport(sampleReport({ notCovered: [{ what: "A", detail: "B", severity: "high" }] })), [
    "report.notCovered[0].severity is not a field this version knows.",
  ]);
});

test("each field of an app is required and no other is known", () => {
  for (const field of ["name", "icon", "usageAtTheEnd", "usageAtTheEndLabel", "secondsByUsage", "microphoneSeconds", "finding"]) {
    assert.deepEqual(problemsWithReport(sampleReport({ apps: [without(sampleApp(), field)] })), [
      `report.apps[0].${field} is missing.`,
    ]);
  }
  assert.ok(isRefused(reportWithApp({ windowTitle: "Inbox" })));
  assert.ok(isRefused(sampleReport({ apps: {} })));
  assert.ok(isRefused(sampleReport({ apps: ["Helper"] })));
});

test("an app's name and the label of its use at the end are text", () => {
  assert.ok(isRefused(reportWithApp({ name: null })));
  assert.ok(isRefused(reportWithApp({ usageAtTheEndLabel: 3 })));
});

test("an app's use at the end is one of the four kinds", () => {
  for (const usageAtTheEnd of ["activeUse", "passiveUse", "background", "idle"]) {
    assert.ok(!isRefused(reportWithApp({ usageAtTheEnd })), usageAtTheEnd);
  }
  assert.ok(isRefused(reportWithApp({ usageAtTheEnd: "foreground" })));
});

test("an app whose use at the end is written under a name that reads as its use over the session is refused", () => {
  const { usageAtTheEnd, usageAtTheEndLabel, ...rest } = sampleApp();
  assert.ok(isRefused(sampleReport({ apps: [{ ...rest, usage: usageAtTheEnd, usageLabel: usageAtTheEndLabel }] })));
});

test("the seconds in each kind of use are a kind, a label and a count", () => {
  const entry = { usage: "idle", label: "Idle", seconds: 0 };
  assert.ok(!isRefused(reportWithApp({ secondsByUsage: [] })));
  assert.ok(!isRefused(reportWithApp({ secondsByUsage: [entry] })));
  assert.ok(isRefused(reportWithApp({ secondsByUsage: null })));
  assert.ok(isRefused(reportWithApp({ secondsByUsage: [{ ...entry, usage: "asleep" }] })));
  assert.ok(isRefused(reportWithApp({ secondsByUsage: [{ ...entry, label: null }] })));
  assert.ok(isRefused(reportWithApp({ secondsByUsage: [{ ...entry, seconds: -1 }] })));
  assert.ok(isRefused(reportWithApp({ secondsByUsage: [{ ...entry, share: 0.5 }] })));
  assert.ok(isRefused(reportWithApp({ secondsByUsage: [without(entry, "seconds")] })));
});

test("the seconds of one app are counted in unsigned 32 bits, as the app counts them", () => {
  const entry = { usage: "idle", label: "Idle", seconds: MOST_IN_UNSIGNED_32_BITS };
  assert.ok(!isRefused(reportWithApp({ secondsByUsage: [entry] })));
  assert.ok(!isRefused(reportWithApp({ microphoneSeconds: MOST_IN_UNSIGNED_32_BITS })));
  assert.deepEqual(problemsWithReport(reportWithApp({ secondsByUsage: [{ ...entry, seconds: MOST_IN_UNSIGNED_32_BITS + 1 }] })), [
    "report.apps[0].secondsByUsage[0].seconds must be a whole number of seconds from 0 to 4294967295.",
  ]);
  assert.deepEqual(problemsWithReport(reportWithApp({ microphoneSeconds: MOST_IN_UNSIGNED_32_BITS + 1 })), [
    "report.apps[0].microphoneSeconds must be a whole number of seconds from 0 to 4294967295.",
  ]);
});

test("the seconds of a session and of its timeline may pass what 32 bits hold", () => {
  const longStretch = { app: "Meeting", fromSecond: MOST_IN_UNSIGNED_32_BITS, toSecond: MOST_IN_UNSIGNED_32_BITS + 1 };
  assert.ok(!isRefused(reportWithSession({ secondsCovered: MOST_IN_UNSIGNED_32_BITS + 1 })));
  assert.ok(!isRefused(sampleReport({ timeline: [longStretch] })));
});

test("the seconds an app used the microphone are a whole number, 0 or more", () => {
  assert.ok(!isRefused(reportWithApp({ microphoneSeconds: 0 })));
  for (const value of VALUES_THAT_ARE_NOT_A_COUNT_OF_SECONDS) {
    assert.ok(isRefused(reportWithApp({ microphoneSeconds: value })), String(value));
  }
});

test("an app with no finding is accepted", () => {
  assert.deepEqual(problemsWithReport(reportWithApp({ finding: null, icon: null })), []);
});

test("an app with no finding is refused an icon, because only an app with a finding carries one", () => {
  assert.deepEqual(problemsWithReport(reportWithApp({ finding: null })), [
    "report.apps[0].icon must be null, because only an app with a finding carries its icon.",
  ]);
});

test("an app with a finding may have no icon, and an icon is a small PNG", () => {
  assert.deepEqual(problemsWithReport(reportWithApp({ icon: null })), []);
  assert.deepEqual(problemsWithReport(reportWithApp({ icon: pngOfByteCount(MOST_ICON_BYTES) })), []);
  for (const icon of [pngOfByteCount(MOST_ICON_BYTES + 1), `data:image/webp;base64,${WEBP_OF_ONE_PIXEL}`, "https://example.org/icon.png", 7]) {
    assert.deepEqual(problemsWithReport(reportWithApp({ icon })), [
      `report.apps[0].icon must be a PNG image of at most ${MOST_ICON_BYTES} bytes, written as a data: URL in base64.`,
    ]);
  }
});

test("each field of a finding is required and no other is known", () => {
  for (const field of ["level", "label", "isWithinPolicy", "evidence"]) {
    assert.deepEqual(problemsWithReport(reportWithApp({ finding: without(sampleFinding(), field) })), [
      `report.apps[0].finding.${field} is missing.`,
    ]);
  }
  assert.ok(isRefused(reportWithFinding({ score: 0.9 })));
  assert.ok(isRefused(reportWithApp({ finding: "hiddenAssistant" })));
});

test("the level of a finding is one of the three", () => {
  for (const level of ["aiUse", "suspected", "hiddenAssistant"]) {
    assert.ok(!isRefused(reportWithFinding({ level })), level);
  }
  assert.ok(isRefused(reportWithFinding({ level: "none" })));
});

test("the label of a finding is text and whether it is within policy is true or false", () => {
  assert.ok(isRefused(reportWithFinding({ label: null })));
  assert.ok(!isRefused(reportWithFinding({ isWithinPolicy: false })));
  assert.ok(isRefused(reportWithFinding({ isWithinPolicy: "no" })));
  assert.ok(isRefused(reportWithFinding({ isWithinPolicy: null })));
});

test("evidence is a list of what was seen, its measure, which may be null, and the services it names", () => {
  assert.ok(!isRefused(reportWithFinding({ evidence: [] })));
  assert.ok(!isRefused(reportWithFinding({ evidence: [{ seen: "Not signed by any developer", measure: null, services: [] }] })));
  assert.ok(isRefused(reportWithFinding({ evidence: null })));
  assert.ok(isRefused(reportWithFinding({ evidence: [{ seen: "Not signed by any developer", services: [] }] })));
  assert.ok(isRefused(reportWithFinding({ evidence: [{ seen: "Not signed by any developer", measure: null }] })));
  assert.ok(isRefused(reportWithFinding({ evidence: [{ seen: null, measure: null, services: [] }] })));
  assert.ok(isRefused(reportWithFinding({ evidence: [{ seen: "Used the microphone", measure: 1802, services: [] }] })));
  assert.ok(isRefused(reportWithFinding({ evidence: [{ seen: "Used the microphone", measure: null, services: [], windowTitle: "Inbox" }] })));
});

test("a line about services names them as a list of text and has no measure of its own", () => {
  const named = (services, measure = null) => reportWithFinding({ evidence: [{ seen: "Contacted listed AI services", measure, services }] });
  assert.ok(!isRefused(named(["OpenAI", "Deepgram"])));
  assert.ok(isRefused(named("OpenAI, Deepgram")));
  assert.ok(isRefused(named([7])));
  assert.ok(isRefused(named(["OpenAI"], "OpenAI")));
});

test("the timeline is a list of an app and the seconds between which it had focus", () => {
  const stretch = { app: "Meeting", fromSecond: 0, toSecond: 131 };
  assert.ok(!isRefused(sampleReport({ timeline: [stretch] })));
  assert.ok(isRefused(sampleReport({ timeline: null })));
  assert.ok(isRefused(sampleReport({ timeline: [{ ...stretch, app: null }] })));
  assert.ok(isRefused(sampleReport({ timeline: [{ ...stretch, fromSecond: -1 }] })));
  assert.ok(isRefused(sampleReport({ timeline: [{ ...stretch, toSecond: 131.5 }] })));
  assert.ok(isRefused(sampleReport({ timeline: [{ ...stretch, windowTitle: "Inbox" }] })));
  for (const field of ["app", "fromSecond", "toSecond"]) {
    assert.ok(isRefused(sampleReport({ timeline: [without(stretch, field)] })), field);
  }
});

test("a stretch of the timeline must end after it starts", () => {
  const stretch = (fromSecond, toSecond) => sampleReport({ timeline: [{ app: "Meeting", fromSecond: 0, toSecond: 131 }, { app: "Editor", fromSecond, toSecond }] });
  assert.deepEqual(problemsWithReport(stretch(131, 132)), []);
  assert.deepEqual(problemsWithReport(stretch(131, 131)), ["report.timeline[1].toSecond must be more than fromSecond."]);
  assert.deepEqual(problemsWithReport(stretch(131, 9)), ["report.timeline[1].toSecond must be more than fromSecond."]);
});

test("a report file that follows the format is read", () => {
  assert.deepEqual(readReport(JSON.stringify(sampleReport())), { report: sampleReport(), refusal: null });
});

test("a file that is not JSON is refused as unreadable", () => {
  assert.deepEqual(readReport("not a report"), { report: null, refusal: { reason: "unreadable", problems: [] } });
});

test("a report file with its invitation taken out is refused", () => {
  assert.deepEqual(readReport(JSON.stringify(sampleReport({ invitation: null }))).refusal, {
    reason: "invalid",
    problems: ["report.invitation must be an invitation, because only a rehearsal runs without one."],
  });
});

test("a report of a version this page does not know is refused as an unknown version", () => {
  assert.equal(readReport(JSON.stringify(sampleReport({ version: 4 }))).refusal.reason, "unknownVersion");
});

test("a report file that breaks the format is refused with its problems", () => {
  assert.deepEqual(readReport(JSON.stringify(sampleReport({ screenshots: [] }))).refusal, {
    reason: "invalid",
    problems: ["report.screenshots is not a field this version knows."],
  });
  assert.equal(readReport("null").refusal.reason, "invalid");
});

function reportUnderPolicy(policy, finding) {
  return sampleReport({ invitation: sampleInvitation({ policy }), apps: [sampleApp({ finding: sampleFinding(finding) })] });
}

const PLACE_IN_THE_POLICY_TABLE = [
  { level: "aiUse", policy: "notAllowed", isWithinPolicy: false },
  { level: "aiUse", policy: "allowedIfDisclosed", isWithinPolicy: true },
  { level: "aiUse", policy: "allowed", isWithinPolicy: true },
  ...POLICIES.map((policy) => ({ level: "suspected", policy, isWithinPolicy: false })),
  ...POLICIES.map((policy) => ({ level: "hiddenAssistant", policy, isWithinPolicy: false })),
];

for (const { level, policy, isWithinPolicy } of PLACE_IN_THE_POLICY_TABLE) {
  test(`a ${level} finding under ${policy} is accepted only when it is ${isWithinPolicy ? "within" : "outside"} policy`, () => {
    assert.deepEqual(problemsWithReport(reportUnderPolicy(policy, { level, isWithinPolicy })), []);
    assert.deepEqual(problemsWithReport(reportUnderPolicy(policy, { level, isWithinPolicy: !isWithinPolicy })), [
      `report.apps[0].finding.isWithinPolicy must be ${isWithinPolicy}, by the policy table.`,
    ]);
  });
}

test("a rehearsal that carries a finding is refused, with an invitation or with none", () => {
  for (const invitation of [null, sampleInvitation()]) {
    const rehearsal = sampleRehearsal({ invitation });
    assert.deepEqual(problemsWithReport(rehearsal), ["report.apps[0].finding must be null, because the report of a rehearsal carries no finding."]);
  }
});

test("a report file that places a finding against the policy table is refused", () => {
  const file = JSON.stringify(reportUnderPolicy("allowed", { level: "hiddenAssistant", isWithinPolicy: true }));
  assert.equal(readReport(file).refusal.reason, "invalid");
});

test("a count of seconds written with a fraction or an exponent is refused, even when it comes to a whole number", () => {
  for (const literal of ["2569.0", "2.569e3", "2569E0", "-0"]) {
    const file = JSON.stringify(sampleReport()).replace('"secondsCovered":2569', `"secondsCovered":${literal}`);
    assert.deepEqual(readReport(file).refusal, {
      reason: "invalid",
      problems: [`The number ${literal} is not written as a whole number.`],
    });
  }
});

test("a report file that writes a field twice is refused", () => {
  const file = JSON.stringify(sampleReport()).replace('"isRehearsal":false', '"isRehearsal":true,"isRehearsal":false');
  assert.deepEqual(readReport(file).refusal, {
    reason: "invalid",
    problems: ['The field "isRehearsal" is written more than once in one object.'],
  });
});

test("text that is not well formed is refused", () => {
  assert.ok(isRefused(reportWithApp({ name: "\ud800" })));
  const file = JSON.stringify(sampleReport()).replace('"name":"Helper"', '"name":"\\ud800"');
  assert.deepEqual(readReport(file).refusal, { reason: "invalid", problems: ["report.apps[0].name must be text."] });
});
