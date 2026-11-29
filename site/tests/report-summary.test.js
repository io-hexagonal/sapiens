// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  appsWithAFinding,
  appsWithoutAFinding,
  coverageInWords,
  durationInWords,
  focusLanes,
  hasNoFindings,
  offsetFromStart,
  partsOfTheOperatingSystemLeftOutInWords,
  sealInWords,
  stretchesInWords,
  summaryOfReport,
  titleOfReport,
  useAtTheEndInWords,
  useInWords,
  useOverTheSessionInWords,
  writtenByInWords,
} from "../assets/report-summary.js";
import { sampleApp, sampleFinding, sampleInvitation, sampleReport, sampleSession } from "./samples.js";
import { sharedWordingFixture } from "./shared-fixtures.js";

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

test("nothing was found only when no app has a finding", () => {
  assert.equal(hasNoFindings(sampleReport({ apps: [] })), true);
  assert.equal(hasNoFindings(sampleReport({ apps: [sampleApp({ finding: null }), sampleApp({ finding: null })] })), true);
  assert.equal(hasNoFindings(sampleReport({ apps: [sampleApp({ finding: null }), sampleApp()] })), false);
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
  assert.deepEqual(useOverTheSessionInWords(sampleApp()), ["Background activity for 31m 00s", "Used the microphone for 30m 02s"]);
  assert.deepEqual(useOverTheSessionInWords(sampleApp({ microphoneSeconds: 0 })), ["Background activity for 31m 00s"]);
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
  assert.equal(useAtTheEndInWords(activeThenQuiet), "Idle when the session ended");
  assert.equal(useInWords(activeThenQuiet), "In active use for 40m 00s. Idle for 2m 00s. Idle when the session ended");
});

test("an app's use is its use over the session followed by how it stood at the end", () => {
  assert.equal(
    useInWords(sampleApp()),
    "Background activity for 31m 00s. Used the microphone for 30m 02s. Background activity when the session ended",
  );
});

test("a kind of use with no seconds is not said, and an app with none has only how it stood at the end", () => {
  const entry = { usage: "passiveUse", label: "In passive use", seconds: 0 };
  assert.deepEqual(useOverTheSessionInWords(sampleApp({ secondsByUsage: [entry], microphoneSeconds: 0 })), []);
  assert.equal(useInWords(sampleApp({ secondsByUsage: [], microphoneSeconds: 0 })), "Background activity when the session ended");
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

test("a sealed report that opened is said to be unchanged, and the seal is not said to show who wrote it", () => {
  const { statement, meaning } = sealInWords(sampleReport(), true);
  assert.equal(statement, "Opened unchanged.");
  assert.match(meaning, /Nothing in it has changed since it was sealed/);
  assert.match(meaning, /does not show which program wrote it/);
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
  assert.match(meaning, /A rehearsal is saved as plain text/);
  assert.doesNotMatch(meaning, /arrives sealed/);
});

test("which Sapiens wrote the report is given as the app's own statement, and never as confirmed", () => {
  const words = writtenByInWords(sampleReport({ writtenBy: { version: "0.1", build: "1" } }));
  assert.equal(words, "The app that wrote it says it is Sapiens 0.1, build 1. That is the app's own statement, and nothing here confirms it.");
});

test("nothing said of the seal or the writer uses a word that reads as proof", () => {
  const rehearsal = sampleReport({ session: sampleSession({ isRehearsal: true }) });
  const everythingSaid = [sealInWords(sampleReport(), true), sealInWords(sampleReport(), false), sealInWords(rehearsal, false)]
    .flatMap(({ statement, meaning }) => [statement, meaning])
    .concat(writtenByInWords(sampleReport()));
  for (const sentence of everythingSaid) {
    assert.doesNotMatch(sentence, /verified|proof|proves|genuine|authentic|trusted|suspicious|cheat/i);
  }
});
