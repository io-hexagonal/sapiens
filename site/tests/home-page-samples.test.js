// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { SAMPLE_ON_THE_PAGE, SAMPLES, saidOfSample } from "../assets/home-page-samples.js";
import { readingHelp } from "../assets/reading-help.js";
import { sharedFormatFixture, sharedWordingFixture } from "./shared-fixtures.js";

const HOME_PAGE = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const report = sharedFormatFixture("report.json");
const [appWithAFinding] = report.apps;
const linesOfEvidenceOnThePage = HOME_PAGE.match(/<ul class="ledger">(.*?)<\/ul>/s)[1].match(/<li>/g).length;

test("the sample the page is written with is the report as specified", () => {
  assert.deepEqual(SAMPLE_ON_THE_PAGE, { title: report.invitation.title, company: report.invitation.company, appName: appWithAFinding.name });
  assert.equal(SAMPLES[0], SAMPLE_ON_THE_PAGE);
  assert.ok(HOME_PAGE.includes(`<p class="specimen-title">${SAMPLE_ON_THE_PAGE.title}</p>`));
});

test("there are three samples, each of another kind of session", () => {
  assert.equal(SAMPLES.length, 3);
  assert.equal(new Set(SAMPLES.map((sample) => sample.title)).size, 3);
  assert.equal(new Set(SAMPLES.map((sample) => sample.appName)).size, 3);
});

test("what the other samples found is said in lines, labels, uses and services the core writes", () => {
  const { readings } = sharedWordingFixture("report-readings.json");
  const appsTheCoreWroteOf = [report, ...readings.map((reading) => reading.report)].flatMap((written) => written.apps);
  const findings = appsTheCoreWroteOf.map((app) => app.finding).filter((finding) => finding !== null);
  const linesOfTheCore = new Set(findings.flatMap((finding) => finding.evidence.map((evidence) => evidence.seen)));
  const labelOfLevel = new Map(findings.map((finding) => [finding.level, finding.label]));
  const usesOfTheCore = new Set(appsTheCoreWroteOf.flatMap((app) => [app.usageAtTheEndLabel, ...app.secondsByUsage.map((entry) => entry.label)]));
  const listedServices = sharedFormatFixture("listed-ai-services.json");
  for (const sample of SAMPLES.slice(1)) {
    assert.equal(sample.finding.label, labelOfLevel.get(sample.finding.level), sample.title);
    assert.equal(sample.evidence.length, linesOfEvidenceOnThePage, "every card is as tall as the one on the page");
    assert.equal(sample.appsWithNothingFound.length, 3);
    for (const { seen, services = [] } of sample.evidence) {
      assert.ok(linesOfTheCore.has(seen), seen);
      assert.deepEqual(services.filter((name) => !listedServices.includes(name)), []);
    }
    for (const { use } of [sample, ...sample.appsWithNothingFound]) {
      assert.ok(usesOfTheCore.has(use.split(" for ")[0]), use);
    }
  }
});

test("what the page says of another sample is what the report page would say of that company and app", () => {
  const { question } = readingHelp({ appName: appWithAFinding.name, finding: appWithAFinding.finding, policy: report.invitation.policy });
  for (const sample of SAMPLES) {
    const asked = readingHelp({ appName: sample.appName, finding: appWithAFinding.finding, policy: report.invitation.policy }).question;
    assert.equal(saidOfSample(question, sample), asked);
    assert.equal(saidOfSample(`${report.invitation.company}. AI tools are not allowed.`, sample), `${sample.company}. AI tools are not allowed.`);
  }
});
