// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  appsWithAFinding,
  appsWithoutAFinding,
  durationInWords,
  focusLanes,
  hasNoFindings,
  offsetFromStart,
  summaryOfReport,
  titleOfReport,
  useInWords,
} from "../assets/report-summary.js";
import { sampleApp, sampleFinding, sampleInvitation, sampleReport, sampleSession } from "./samples.js";

const IN_LONDON = { locale: "en-GB", timeZone: "Europe/London" };

test("a duration is said in hours, minutes and seconds, leaving out leading zeros", () => {
  assert.equal(durationInWords(0), "0s");
  assert.equal(durationInWords(59), "59s");
  assert.equal(durationInWords(60), "1m 00s");
  assert.equal(durationInWords(1690), "28m 10s");
  assert.equal(durationInWords(3599), "59m 59s");
  assert.equal(durationInWords(3600), "1h 00m 00s");
  assert.equal(durationInWords(3725), "1h 02m 05s");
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

test("an app's use is said with the time spent in it and the time it used the microphone", () => {
  assert.equal(useInWords(sampleApp()), "Background activity for 31m 00s. Used the microphone for 30m 02s");
});

test("an app that never used the microphone has only its use said", () => {
  assert.equal(useInWords(sampleApp({ microphoneSeconds: 0 })), "Background activity for 31m 00s");
});

test("an app with no seconds recorded for its current use has the use said without a time", () => {
  assert.equal(useInWords(sampleApp({ usage: "idle", usageLabel: "Idle", microphoneSeconds: 0 })), "Idle");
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

test("a stretch with no length, or one that ends before it starts, is left out", () => {
  const report = sampleReport({
    timeline: [
      { app: "Meeting", fromSecond: 10, toSecond: 10 },
      { app: "Editor", fromSecond: 20, toSecond: 5 },
    ],
  });
  assert.deepEqual(focusLanes(report), []);
});

test("a session with nothing in focus has no lanes", () => {
  assert.deepEqual(focusLanes(sampleReport({ session: sampleSession({ secondsCovered: 0 }), timeline: [] })), []);
});
