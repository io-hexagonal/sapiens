// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { SAMPLE_ON_THE_PAGE, SAMPLES, sampleAfter, saidOfSample } from "../assets/home-page-samples.js";
import { readingHelp } from "../assets/reading-help.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const HOME_PAGE = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const report = sharedFormatFixture("report.json");
const [appWithAFinding] = report.apps;

test("the sample the page is written with is the report as specified", () => {
  assert.deepEqual(SAMPLE_ON_THE_PAGE, { title: report.invitation.title, company: report.invitation.company, appName: appWithAFinding.name });
  assert.equal(SAMPLES[0], SAMPLE_ON_THE_PAGE);
  assert.ok(HOME_PAGE.includes(`<p class="specimen-title">${SAMPLE_ON_THE_PAGE.title}</p>`));
});

test("the samples come round in turn, each of another kind of session", () => {
  assert.equal(SAMPLES.length, 3);
  assert.equal(new Set(SAMPLES.map((sample) => sample.title)).size, 3);
  assert.equal(sampleAfter(SAMPLES[0]), SAMPLES[1]);
  assert.equal(sampleAfter(SAMPLES[2]), SAMPLES[0]);
});

test("what the page says of another sample is what the report page would say of that company and app", () => {
  const { question } = readingHelp({ appName: appWithAFinding.name, finding: appWithAFinding.finding, policy: report.invitation.policy });
  for (const sample of SAMPLES) {
    const asked = readingHelp({ appName: sample.appName, finding: appWithAFinding.finding, policy: report.invitation.policy }).question;
    assert.equal(saidOfSample(question, sample), asked);
    assert.equal(saidOfSample(`${report.invitation.company}. AI tools are not allowed.`, sample), `${sample.company}. AI tools are not allowed.`);
  }
});
