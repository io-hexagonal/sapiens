// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { NOT_COVERED, NOTHING_FOUND } from "../assets/evidence-wording.js";
import { monogramOf } from "../assets/monogram.js";
import { readingHelp } from "../assets/reading-help.js";
import { coverageInWords, durationInWords, summaryOfReport, titleOfReport, usageOverTheSessionInWords } from "../assets/report-summary.js";
import { servicesInWords } from "../assets/service-marks.js";
import { sharedFormatFixture, sharedWordingFixture } from "./shared-fixtures.js";

const HOME_PAGE = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const REPORT_PAGE = readFileSync(new URL("../report/index.html", import.meta.url), "utf8");
const REPORT_VIEW = readFileSync(new URL("../assets/report-view.js", import.meta.url), "utf8");
const SAMPLE_REPORT = /<figure class="specimen"[^>]*>(.*?)<\/figure>/s;
const TEXT_BETWEEN_TAGS = />([^<>]+)</g;
const LABEL_OF_AN_ELEMENT = /aria-label="([^"]*)"/g;
const MINUTES_AND_SECONDS = /^(\d+)m (\d{2})s$/;
const SECONDS_IN_A_MINUTE = 60;
const NAME_OF_THE_WINDOW = "Sapiens";
const LABEL_OF_THE_SAMPLE = "A sample report";
const APPS_WITH_NOTHING_FOUND_THAT_ONLY_THE_SAMPLE_HAS = ["Editor", "Meeting", "Browser"];
const HEADING_OF_THE_APPS_WITH_NOTHING_FOUND = "Three other apps";

const report = sharedFormatFixture("report.json");
const { readAt, readings } = sharedWordingFixture("report-readings.json");
const [appWithAFinding] = report.apps;
const reportsTheCoreWrote = [report, ...readings.map((reading) => reading.report)];
const appsTheCoreWroteOf = reportsTheCoreWrote.flatMap((written) => written.apps);
const usageLabelsOfTheCore = new Set(appsTheCoreWroteOf.flatMap((app) => [app.usageAtTheEndLabel, ...app.secondsByUsage.map((entry) => entry.label)]));
const evidenceLinesOfTheCore = new Set(appsTheCoreWroteOf.flatMap((app) => app.finding?.evidence ?? []).map((evidence) => evidence.seen));

const sampleReport = HOME_PAGE.match(SAMPLE_REPORT)[1];
const textsOfTheSample = Array.from(sampleReport.matchAll(TEXT_BETWEEN_TAGS), (match) => match[1].trim()).filter((text) => text !== "");
const labelsOfTheSample = Array.from(HOME_PAGE.match(SAMPLE_REPORT)[0].matchAll(LABEL_OF_AN_ELEMENT), (match) => match[1]);

function isADurationAsTheReportPageWritesIt(text) {
  const parts = text.match(MINUTES_AND_SECONDS);
  return parts !== null && durationInWords(Number(parts[1]) * SECONDS_IN_A_MINUTE + Number(parts[2])) === text;
}

function isUseInTheWordsOfTheCore(text) {
  if (usageLabelsOfTheCore.has(text)) {
    return true;
  }
  const [label, duration, ...more] = text.split(" for ");
  return more.length === 0 && usageLabelsOfTheCore.has(label) && isADurationAsTheReportPageWritesIt(duration ?? "");
}

function whatTheReportPageSaysOfTheReportAsSpecified() {
  const { question } = readingHelp({ appName: appWithAFinding.name, finding: appWithAFinding.finding, policy: report.invitation.policy });
  return [
    titleOfReport(report),
    summaryOfReport(report, readAt),
    coverageInWords(report.session, readAt),
    ...report.notCovered.flatMap(({ what, detail }) => [what, detail]),
    NOT_COVERED,
    NOTHING_FOUND,
    appWithAFinding.name,
    monogramOf(appWithAFinding.name),
    usageOverTheSessionInWords(appWithAFinding)[0],
    appWithAFinding.finding.label,
    ...appWithAFinding.finding.evidence.flatMap(({ seen, measure }) => (measure === null ? [seen] : [seen, measure])),
    durationInWords(appWithAFinding.microphoneSeconds),
    question,
  ];
}

test("the sample report on the home page is found, and has text", () => {
  assert.ok(textsOfTheSample.length > 20);
});

test("every piece of text in the sample report is what the report page says of the report as specified, or words the core writes", () => {
  const said = new Set([
    ...whatTheReportPageSaysOfTheReportAsSpecified(),
    NAME_OF_THE_WINDOW,
    HEADING_OF_THE_APPS_WITH_NOTHING_FOUND,
    ...APPS_WITH_NOTHING_FOUND_THAT_ONLY_THE_SAMPLE_HAS,
  ]);
  const wordsOfTheReportPageItself = textsOfTheSample.filter((text) => REPORT_PAGE.includes(`>${text}<`) || REPORT_VIEW.includes(`name: "${text}"`));
  const unaccountedFor = textsOfTheSample.filter(
    (text) => !said.has(text) && !evidenceLinesOfTheCore.has(text) && !isUseInTheWordsOfTheCore(text) && !wordsOfTheReportPageItself.includes(text),
  );
  assert.deepEqual(unaccountedFor, []);
});

test("the sample report says everything the report page says first of the report as specified", () => {
  const { question } = readingHelp({ appName: appWithAFinding.name, finding: appWithAFinding.finding, policy: report.invitation.policy });
  for (const said of [
    titleOfReport(report),
    summaryOfReport(report, readAt),
    coverageInWords(report.session, readAt),
    report.notCovered[0].what,
    report.notCovered[0].detail,
    NOT_COVERED,
    appWithAFinding.finding.label,
    usageOverTheSessionInWords(appWithAFinding)[0],
    ...appWithAFinding.finding.evidence.map((evidence) => evidence.seen),
    question,
    NOTHING_FOUND,
  ]) {
    assert.ok(textsOfTheSample.includes(said), said);
  }
});

test("the sample report names the services and the app as the report page labels them", () => {
  const services = appWithAFinding.finding.evidence.find((evidence) => evidence.services.length > 0).services;
  assert.deepEqual(labelsOfTheSample, [LABEL_OF_THE_SAMPLE, appWithAFinding.name, servicesInWords(services)]);
});

test("the sample report lists the three apps with nothing found that its heading counts", () => {
  assert.equal(APPS_WITH_NOTHING_FOUND_THAT_ONLY_THE_SAMPLE_HAS.filter((name) => textsOfTheSample.includes(name)).length, 3);
});
