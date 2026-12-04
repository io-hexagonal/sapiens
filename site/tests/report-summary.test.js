// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  appsWithAFinding,
  appsWithoutAFinding,
  cameraAndMicrophoneGroups,
  cameraAndMicrophoneLines,
  coverageInWords,
  durationInWords,
  focusLanes,
  hasNoFindings,
  howTheSessionDiffersFromTheSchedule,
  offsetFromStart,
  partsOfTheOperatingSystemLeftOutInWords,
  scheduleInWords,
  sealInWords,
  stretchesInWords,
  summaryOfReport,
  titleOfReport,
  usageAtTheEndInWords,
  usageInWords,
  usageOverTheSessionInWords,
  writtenByInWords,
} from "../assets/report-summary.js";
import { readFileSync } from "node:fs";
import { NO_PICTURE_AND_NO_SOUND_READ } from "../assets/evidence-wording.js";
import { OTHER_SOFTWARE_DEVICES } from "../assets/reading-help.js";
import { NO_CAMERA_OR_MICROPHONE_LINE, sampleApp, sampleFinding, sampleInvitation, sampleReport, sampleSession } from "./samples.js";
import { sharedFormatFixture, sharedWordingFixture } from "./shared-fixtures.js";
import { wordsNeverSaidOfDevicesIn } from "./words-never-said-of-devices.js";
import { wordsNeverSaidIn } from "./words-never-said.js";

const IN_LONDON = { locale: "en-GB", timeZone: "Europe/London" };

test("a duration is written as the core writes it, in the words shared with the app", () => {
  for (const { seconds, inWords } of sharedWordingFixture("durations.json").durations) {
    assert.equal(durationInWords(seconds), inWords, `${seconds} seconds`);
  }
});

test("a moment in the session is written as minutes and seconds from its start", () => {
  assert.equal(offsetFromStart(0), "0:00");
  assert.equal(offsetFromStart(131), "2:11");
  assert.equal(offsetFromStart(3725), "1:02:05");
});

test("apps with a finding are listed most serious first, keeping the report's order within a level", () => {
  const app = (name, level) => sampleApp({ name, finding: level === null ? null : sampleFinding({ level }) });
  const report = sampleReport({
    apps: [app("Editor", "aiUse"), app("Notes", null), app("Overlay", "suspected"), app("Helper", "hiddenAssistant"), app("Browser", "aiUse")],
  });
  assert.deepEqual(appsWithAFinding(report).map((found) => found.name), ["Helper", "Overlay", "Editor", "Browser"]);
  assert.deepEqual(appsWithoutAFinding(report).map((quiet) => quiet.name), ["Notes"]);
  assert.equal(report.apps[0].name, "Editor");
});

test("a report is titled after its interview, or says that there was no invitation", () => {
  assert.equal(titleOfReport(sampleReport()), "Senior engineer interview");
  assert.equal(titleOfReport(sampleReport({ invitation: null })), "A session with no invitation");
});

test("the summary names the company, the day and the policy", () => {
  assert.match(summaryOfReport(sampleReport(), IN_LONDON), /^Northwind\. Friday,? 4 December 2026\. AI tools are not allowed\.$/);
  const allowed = sampleReport({ invitation: sampleInvitation({ policy: "allowed" }) });
  assert.match(summaryOfReport(allowed, IN_LONDON), /\. AI tools are allowed\.$/);
});

test("the summary of a session with no invitation says there is no policy to compare it with", () => {
  assert.match(
    summaryOfReport(sampleReport({ invitation: null }), IN_LONDON),
    /^Friday,? 4 December 2026\. There was no invitation, so there is no policy to compare it with\.$/,
  );
});

test("the day in the summary is the day where the reader is", () => {
  const lateInUtc = sampleReport({ session: sampleSession({ startedAt: "2026-12-04T23:30:00Z" }) });
  assert.match(summaryOfReport(lateInUtc, { locale: "en-GB", timeZone: "Asia/Tokyo" }), /Saturday,? 5 December 2026/);
});

test("nothing was found only when no app has a finding and the camera and microphone part has no finding", () => {
  const withNoFinding = (changes) => sampleReport({ cameraAndMicrophone: { ...sampleReport().cameraAndMicrophone, finding: null }, ...changes });
  assert.equal(hasNoFindings(withNoFinding({ apps: [] })), true);
  assert.equal(hasNoFindings(withNoFinding({ apps: [sampleApp({ finding: null }), sampleApp({ finding: null })] })), true);
  assert.equal(hasNoFindings(withNoFinding({ apps: [sampleApp({ finding: null }), sampleApp()] })), false);
  assert.equal(hasNoFindings(sampleReport({ apps: [] })), false);
  assert.equal(hasNoFindings(sharedFormatFixture("report-version-2.json")), false);
  assert.equal(hasNoFindings({ ...sharedFormatFixture("report-version-2.json"), apps: [] }), true);
});

test("the parts of the operating system left out are said as a count, and not at all when there were none", () => {
  assert.equal(partsOfTheOperatingSystemLeftOutInWords(sampleReport({ partsOfTheOperatingSystemLeftOut: 0 })), null);
  assert.equal(
    partsOfTheOperatingSystemLeftOutInWords(sampleReport({ partsOfTheOperatingSystemLeftOut: 1 })),
    "Not listed: 1 part of the operating system that only ran in the background and did nothing that bears on a finding.",
  );
  assert.equal(
    partsOfTheOperatingSystemLeftOutInWords(sampleReport({ partsOfTheOperatingSystemLeftOut: 14 })),
    "Not listed: 14 parts of the operating system that only ran in the background and did nothing that bears on a finding.",
  );
});

test("an app's use over the session is the time in each kind of use, then the time it used the microphone", () => {
  assert.deepEqual(usageOverTheSessionInWords(sampleApp()), ["Background activity for 31m 00s", "Used the microphone for 30m 02s"]);
  assert.deepEqual(usageOverTheSessionInWords(sampleApp({ microphoneSeconds: 0 })), ["Background activity for 31m 00s"]);
});

test("how an app stood at the end is said as the end and never as its use over the session", () => {
  const activeThenQuiet = sampleApp({
    usageAtTheEnd: "idle",
    usageAtTheEndLabel: "Idle",
    secondsByUsage: [
      { usage: "activeUse", label: "In active use", seconds: 2400 },
      { usage: "idle", label: "Idle", seconds: 120 },
    ],
    microphoneSeconds: 0,
  });
  assert.equal(usageAtTheEndInWords(activeThenQuiet), "Idle when the session ended");
  assert.equal(usageInWords(activeThenQuiet), "In active use for 40m 00s. Idle for 2m 00s. Idle when the session ended");
});

test("an app's use is its use over the session followed by how it stood at the end", () => {
  assert.equal(
    usageInWords(sampleApp()),
    "Background activity for 31m 00s. Used the microphone for 30m 02s. Background activity when the session ended",
  );
});

test("a kind of use with no seconds is not said, and an app with none has only how it stood at the end", () => {
  const entry = { usage: "passiveUse", label: "In passive use", seconds: 0 };
  assert.deepEqual(usageOverTheSessionInWords(sampleApp({ secondsByUsage: [entry], microphoneSeconds: 0 })), []);
  assert.equal(usageInWords(sampleApp({ secondsByUsage: [], microphoneSeconds: 0 })), "Background activity when the session ended");
});

test("each app that had focus gets one lane, in order of first focus, with its stretches as shares of the session", () => {
  const report = sampleReport({
    session: sampleSession({ secondsCovered: 1000 }),
    timeline: [
      { app: "Meeting", fromSecond: 0, toSecond: 100 },
      { app: "Editor", fromSecond: 100, toSecond: 600 },
      { app: "Meeting", fromSecond: 750, toSecond: 1000 },
    ],
  });
  assert.deepEqual(focusLanes(report), [
    {
      app: "Meeting",
      secondsInFocus: 350,
      stretches: [
        { fromSecond: 0, toSecond: 100, startShare: 0, widthShare: 0.1 },
        { fromSecond: 750, toSecond: 1000, startShare: 0.75, widthShare: 0.25 },
      ],
    },
    { app: "Editor", secondsInFocus: 500, stretches: [{ fromSecond: 100, toSecond: 600, startShare: 0.1, widthShare: 0.5 }] },
  ]);
});

test("a stretch that runs past the seconds covered still fits inside its lane", () => {
  const report = sampleReport({
    session: sampleSession({ secondsCovered: 100 }),
    timeline: [{ app: "Meeting", fromSecond: 100, toSecond: 200 }],
  });
  assert.deepEqual(focusLanes(report)[0].stretches[0], { fromSecond: 100, toSecond: 200, startShare: 0.5, widthShare: 0.5 });
});

test("a lane is said aloud as the app and each stretch it was in front, from the start of the session", () => {
  const report = sampleReport({
    timeline: [
      { app: "Meeting", fromSecond: 0, toSecond: 131 },
      { app: "Editor", fromSecond: 131, toSecond: 2000 },
      { app: "Meeting", fromSecond: 2000, toSecond: 2569 },
    ],
  });
  const [meeting, editor] = focusLanes(report);
  assert.equal(stretchesInWords(meeting), "Meeting was in front from 0:00 to 2:11, and from 33:20 to 42:49.");
  assert.equal(stretchesInWords(editor), "Editor was in front from 2:11 to 33:20.");
});

test("coverage is said as the start and end where the reader is, the time observed and how the session ended", () => {
  assert.equal(coverageInWords(sampleSession(), IN_LONDON), "10:02 to 10:45 (GMT). 42m 49s observed. It ended on schedule.");
  assert.match(coverageInWords(sampleSession({ endedBy: "candidate" }), IN_LONDON), /observed\. The candidate ended it\.$/);
});

test("a session with nothing in focus has no lanes", () => {
  assert.deepEqual(focusLanes(sampleReport({ session: sampleSession({ secondsCovered: 0 }), timeline: [] })), []);
});

test("a sealed report that opened is said once to be unchanged, and that its invitation is the one the interviewer made", () => {
  const { statement, meaning } = sealInWords(sampleReport(), true);
  assert.equal(statement, "Opened unchanged.");
  assert.equal(meaning, "Nothing in this report has changed since it was sealed for this invitation, and the invitation in it is the one you made.");
});

test("a report opened with a key given on the page, where the browser kept another for the invitation, says so", () => {
  const { statement, meaning } = sealInWords(sampleReport(), true, true);
  assert.equal(statement, "Opened unchanged.");
  assert.match(meaning, /opened with the reading key you gave on this page, which is not the one this browser kept/);
});

test("a plain report of a session is said not to be sealed, and that anyone can write or change one", () => {
  const { statement, meaning } = sealInWords(sampleReport(), false);
  assert.equal(statement, "Not sealed.");
  assert.match(meaning, /The report of a session arrives sealed/);
  assert.match(meaning, /anyone can write or change/);
});

test("a rehearsal is said not to be sealed, without saying a session's report should be", () => {
  const rehearsal = sampleReport({ session: sampleSession({ isRehearsal: true }) });
  const { statement, meaning } = sealInWords(rehearsal, false);
  assert.equal(statement, "Not sealed.");
  assert.match(meaning, /A rehearsal is saved as plain text and carries no finding/);
  assert.doesNotMatch(meaning, /arrives sealed/);
});

test("which Sapiens wrote the report is given as the app's own statement, and never as confirmed", () => {
  const words = writtenByInWords(sampleReport({ writtenBy: { version: "0.1", build: "1" } }));
  assert.equal(words, "Written by Sapiens 0.1, build 1, as the app itself states. Nothing here confirms which app wrote it.");
});

test("the seal and the writer are each said once, and the writer is always called an app", () => {
  const everythingSaid = `${sealInWords(sampleReport(), true).meaning} ${writtenByInWords(sampleReport())}`;
  assert.doesNotMatch(everythingSaid, /program/);
  assert.equal(everythingSaid.match(/changed/g).length, 1);
  assert.equal(everythingSaid.match(/confirms/g).length, 1);
});

test("the schedule of the invitation is said beside when the session ran, where the reader is", () => {
  assert.equal(scheduleInWords(sampleInvitation(), IN_LONDON), "Friday, 4 December 2026, 10:00 to 10:45 (GMT). 45 minutes asked for.");
});

test("a session that ran within the scheduled time for most of the minutes asked for differs in nothing", () => {
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport()), null);
  const startingLateAndRunningOver = sampleSession({ startedAt: "2026-12-04T10:40:00Z", endedAt: "2026-12-04T11:25:00Z", secondsCovered: 2700 });
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport({ session: startingLateAndRunningOver })), null);
});

test("a session no part of which ran within the scheduled time is said to be outside it, the day before or the hour after", () => {
  const theDayBefore = sampleSession({ startedAt: "2026-12-03T10:02:11Z", endedAt: "2026-12-03T10:45:00Z" });
  const rightAfter = sampleSession({ startedAt: "2026-12-04T10:45:00Z", endedAt: "2026-12-04T11:30:00Z" });
  for (const session of [theDayBefore, rightAfter]) {
    const difference = howTheSessionDiffersFromTheSchedule(sampleReport({ session }));
    assert.equal(difference.statement, "Not at the scheduled time.");
    assert.match(difference.meaning, /No part of this session ran within the time the invitation set/);
    assert.match(difference.meaning, /One invitation can start more than one session/);
  }
});

test("a session that ends before it started is said so beside its times, and is not refused", () => {
  const endingBeforeItStarted = sampleSession({ startedAt: "2026-12-04T10:30:00Z", endedAt: "2026-12-04T10:05:00Z", secondsCovered: 2700 });
  assert.equal(
    coverageInWords(endingBeforeItStarted, IN_LONDON),
    "10:30 to 10:05 (GMT). The end is earlier than the start, so the time on this computer was changed during the session. 45m 00s observed. It ended on schedule.",
  );
  assert.doesNotMatch(coverageInWords(sampleSession({ startedAt: "2026-12-04T10:30:00Z", endedAt: "2026-12-04T10:30:00Z" }), IN_LONDON), /earlier than the start/);
});

test("a session that ends before it started is held to the schedule by its start and the seconds it covered", () => {
  const startedInTheScheduleByAClockSetBack = sampleSession({ startedAt: "2026-12-04T10:30:00Z", endedAt: "2026-12-04T09:55:00Z", secondsCovered: 2700 });
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport({ session: startedInTheScheduleByAClockSetBack })), null);
  const theDayBefore = sampleSession({ startedAt: "2026-12-03T10:30:00Z", endedAt: "2026-12-03T10:05:00Z", secondsCovered: 2700 });
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport({ session: theDayBefore })).statement, "Not at the scheduled time.");
});

test("a session observed for less than half the minutes asked for is said to be much shorter, with both lengths", () => {
  const short = sampleSession({ endedAt: "2026-12-04T10:07:11Z", endedBy: "candidate", secondsCovered: 300 });
  const difference = howTheSessionDiffersFromTheSchedule(sampleReport({ session: short }));
  assert.equal(difference.statement, "Much shorter than scheduled.");
  assert.match(difference.meaning, /^5m 00s were observed of the 45 minutes the invitation asked for\./);
  const justHalf = sampleSession({ secondsCovered: 1350 });
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport({ session: justHalf })), null);
});

test("a rehearsal is held to no schedule", () => {
  const rehearsalTheDayBefore = sampleSession({ isRehearsal: true, startedAt: "2026-12-03T10:02:11Z", endedAt: "2026-12-03T10:03:00Z", secondsCovered: 49 });
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport({ session: rehearsalTheDayBefore, apps: [] })), null);
  assert.equal(howTheSessionDiffersFromTheSchedule(sampleReport({ invitation: null, session: rehearsalTheDayBefore, apps: [] })), null);
});

test("nothing said of the seal or the writer uses a word that reads as proof", () => {
  const rehearsal = sampleReport({ session: sampleSession({ isRehearsal: true }) });
  const outsideTheSchedule = sampleReport({ session: sampleSession({ startedAt: "2026-12-03T10:02:11Z", endedAt: "2026-12-03T10:45:00Z" }) });
  const everythingSaid = [sealInWords(sampleReport(), true), sealInWords(sampleReport(), true, true), sealInWords(sampleReport(), false), sealInWords(rehearsal, false), howTheSessionDiffersFromTheSchedule(outsideTheSchedule)]
    .flatMap(({ statement, meaning }) => [statement, meaning])
    .concat(writtenByInWords(sampleReport()));
  for (const sentence of everythingSaid) {
    assert.deepEqual(wordsNeverSaidIn(sentence), [], sentence);
    assert.doesNotMatch(sentence, /proof|proves|genuine|authentic|trusted/i);
  }
});

test("the camera and microphone part is shown as the cameras of the computer, then the sound inputs of each app, in the report's own lines", () => {
  const report = sampleReport();
  const groups = cameraAndMicrophoneGroups(report);
  assert.deepEqual(
    groups.map((group) => group.of),
    ["Cameras on this computer", "Microphone of Meeting"],
  );
  assert.deepEqual(groups[0].lines, report.cameraAndMicrophone.cameras);
  assert.deepEqual(groups[1].lines, report.cameraAndMicrophone.soundInputs[0].lines);
  assert.match(groups[1].lines[0].note, /This does not show that the voice was changed/);
});

test("a report with no camera line has no group of cameras, and one that states nothing has no group at all", () => {
  const { soundInputs } = sampleReport().cameraAndMicrophone;
  const withoutCameras = sampleReport({ cameraAndMicrophone: { cameras: [], soundInputs, programsByName: [] } });
  assert.deepEqual(
    cameraAndMicrophoneGroups(withoutCameras).map((group) => group.of),
    ["Microphone of Meeting"],
  );
  assert.deepEqual(cameraAndMicrophoneGroups(sampleReport({ cameraAndMicrophone: NO_CAMERA_OR_MICROPHONE_LINE })), []);
});

test("a report of version 1 has no camera and microphone group, and nothing is said in its place", () => {
  assert.deepEqual(cameraAndMicrophoneGroups(sharedFormatFixture("report-version-1.json")), []);
});

test("an app's sound inputs are headed by the name the app is shown under", () => {
  const line = { seen: "Used the built-in microphone", measure: "40s", note: null };
  const report = sampleReport({ cameraAndMicrophone: { cameras: [], soundInputs: [{ app: "claude", lines: [line] }], programsByName: [] } });
  assert.deepEqual(cameraAndMicrophoneGroups(report), [{ of: "Microphone of Claude", lines: [line] }]);
});

test("a program matched by its name has a group of its own, after the sound inputs, that does not call it a sound input", () => {
  const input = { seen: "Used the built-in microphone", measure: "40s", note: null };
  const match = {
    seen: "Used the microphone, and has the name of a known face or voice changer",
    measure: "40s",
    note: "Matched by name only. This does not show that it was used on the call, or on anything.",
  };
  const stated = { cameras: [], soundInputs: [{ app: "Voicemod", lines: [input] }], programsByName: [{ app: "Voicemod", lines: [match] }] };
  const groups = cameraAndMicrophoneGroups(sampleReport({ cameraAndMicrophone: stated }));
  assert.deepEqual(groups, [
    { of: "Microphone of Voicemod", lines: [input] },
    { of: "Programs by name: Voicemod", lines: [match] },
  ]);
  const onlyTheName = cameraAndMicrophoneGroups(sampleReport({ cameraAndMicrophone: { ...stated, soundInputs: [] } }));
  assert.deepEqual(onlyTheName.map((group) => group.of), ["Programs by name: Voicemod"]);
  assert.doesNotMatch(onlyTheName[0].of, /sound input/i);
});

test("the lines of the camera and microphone part are given one after another, each with the group it is under", () => {
  const stated = {
    cameras: [{ seen: "A software camera was on, made by OBS Project", measure: "5m 00s", note: "this does not show that the face was changed" }],
    soundInputs: [{ app: "Meeting", lines: [{ seen: "Used the built-in microphone", measure: "5m 00s", note: null }] }],
    programsByName: [{ app: "Voicemod", lines: [{ seen: "Used the microphone, and has the name of a known face or voice changer", measure: "5m 00s", note: null }] }],
    finding: null,
  };
  assert.deepEqual(
    cameraAndMicrophoneLines(sampleReport({ cameraAndMicrophone: stated })).map(({ of, seen }) => [of, seen]),
    [
      ["Cameras on this computer", "A software camera was on, made by OBS Project"],
      ["Microphone of Meeting", "Used the built-in microphone"],
      ["Programs by name: Voicemod", "Used the microphone, and has the name of a known face or voice changer"],
    ],
  );
  assert.equal(cameraAndMicrophoneLines(sampleReport({ cameraAndMicrophone: stated }))[0].note, "this does not show that the face was changed");
  assert.deepEqual(cameraAndMicrophoneLines(sharedFormatFixture("report-version-1.json")), []);
});

test("the report page shows a camera and microphone part with a finding as an app's finding is shown: a chip, the lines, the question and what is worth knowing", () => {
  const page = readFileSync(new URL("../report/index.html", import.meta.url), "utf8");
  const templateOf = (id) => page.match(new RegExp(`<template id="${id}">(.*?)</template>`, "s"))[1];
  const ofAnApp = templateOf("finding");
  const ofCameraAndMicrophone = templateOf("camera-and-microphone-finding");
  for (const part of ['<details class="finding', '<summary class="app-row">', '<span class="pill" data-slot="pill">', '<ul class="ledger">', '<span class="who">Only you see this</span>', '<p class="ask" data-slot="question">']) {
    assert.ok(ofAnApp.includes(part), part);
    assert.ok(ofCameraAndMicrophone.includes(part), part);
  }
  assert.ok(ofCameraAndMicrophone.indexOf("Only you see this") < ofCameraAndMicrophone.indexOf("Worth knowing"));
  assert.match(ofCameraAndMicrophone, /<span class="who">Worth knowing<\/span>/);
  assert.match(templateOf("device-line-with-its-group"), /data-slot="of".*data-slot="seen".*data-slot="note".*data-slot="measure"/s);
});

test("the report page shows the camera and microphone part after the findings and says it holds facts for the interviewer to weigh", () => {
  const page = readFileSync(new URL("../report/index.html", import.meta.url), "utf8");
  const placeOf = (text) => {
    const place = page.indexOf(text);
    assert.notEqual(place, -1, text);
    return place;
  };
  assert.ok(placeOf('id="observed"') < placeOf('id="camera-and-microphone"'));
  assert.ok(placeOf('id="camera-and-microphone"') < placeOf('id="apps-with-nothing-found"'));
  assert.ok(placeOf('id="camera-and-microphone" hidden') > 0, "hidden until a report states a device");
  const section = page.slice(placeOf('id="camera-and-microphone"'), placeOf('id="apps-with-nothing-found"'));
  assert.match(section, /<h2>Camera and microphone<\/h2>/);
  assert.match(section, /These are facts for you to weigh\./);
  assert.ok(section.includes(NO_PICTURE_AND_NO_SOUND_READ));
  assert.ok(section.includes(OTHER_SOFTWARE_DEVICES));
  assert.match(section, /a second computer/);
  assert.deepEqual(wordsNeverSaidOfDevicesIn(section), []);
  for (const template of ["device-group", "device-line"]) {
    placeOf(`<template id="${template}">`);
  }
});
