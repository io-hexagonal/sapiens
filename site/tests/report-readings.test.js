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
  partsOfTheOperatingSystemLeftOutInWords,
  stretchesInWords,
  summaryOfReport,
  titleOfReport,
  usageInWords,
} from "../assets/report-summary.js";
import { sharedWordingFixture } from "./shared-fixtures.js";

const { readAt, readings } = sharedWordingFixture("report-readings.json");

function readingOf(report) {
  return {
    title: titleOfReport(report),
    summary: summaryOfReport(report, readAt),
    coverage: coverageInWords(report.session, readAt),
    hasNoFindings: hasNoFindings(report),
    appsWithAFinding: appsWithAFinding(report).map((app) => ({ name: app.name, use: usageInWords(app) })),
    appsWithNothingFound: appsWithoutAFinding(report).map((app) => ({ name: app.name, use: usageInWords(app) })),
    partsOfTheOperatingSystemLeftOut: partsOfTheOperatingSystemLeftOutInWords(report),
    focusLanes: focusLanes(report).map((lane) => ({
      app: lane.app,
      timeInFront: durationInWords(lane.secondsInFocus),
      inWords: stretchesInWords(lane),
      stretches: lane.stretches.map(({ startShare, widthShare }) => ({ startShare, widthShare })),
    })),
  };
}

test("the readings are made at one place and cover several reports", () => {
  assert.deepEqual(readAt, { locale: "en-GB", timeZone: "UTC" });
  assert.ok(readings.length > 3);
});

test("every report the core wrote is read in the words the app reads it in", () => {
  for (const { scenario, report, reading } of readings) {
    assert.deepEqual(readingOf(report), reading, scenario);
  }
});
