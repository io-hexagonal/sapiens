// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { SAMPLE_ON_THE_PAGE, SAMPLES, saidOfSample } from "../assets/home-page-samples.js";
import { PILL_STYLE_OF_LEVEL } from "../assets/evidence-wording.js";
import { readingHelp } from "../assets/reading-help.js";
import { cameraAndMicrophoneGroups } from "../assets/report-summary.js";
import { sharedFormatFixture, sharedWordingFixture } from "./shared-fixtures.js";

const HOME_PAGE = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const SCENARIOS = new URL("../../core/fixtures/scenarios/", import.meta.url);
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

const { readings } = sharedWordingFixture("report-readings.json");
const appsTheCoreWroteOf = [report, ...readings.map((reading) => reading.report)].flatMap((written) => written.apps);
const usesOfTheCore = new Set(appsTheCoreWroteOf.flatMap((app) => [app.usageAtTheEndLabel, ...app.secondsByUsage.map((entry) => entry.label)]));
const samplesWithAFinding = SAMPLES.slice(1).filter((sample) => sample.cameraAndMicrophone === undefined);
const samplesOfCameraAndMicrophone = SAMPLES.filter((sample) => sample.cameraAndMicrophone !== undefined);

test("what the other samples found is said in lines, labels, uses and services the core writes", () => {
  const findings = appsTheCoreWroteOf.map((app) => app.finding).filter((finding) => finding !== null);
  const linesOfTheCore = new Set(findings.flatMap((finding) => finding.evidence.map((evidence) => evidence.seen)));
  const labelOfLevel = new Map(findings.map((finding) => [finding.level, finding.label]));
  const listedServices = sharedFormatFixture("listed-ai-services.json");
  assert.equal(samplesWithAFinding.length, 1);
  for (const sample of samplesWithAFinding) {
    assert.equal(sample.finding.label, labelOfLevel.get(sample.finding.level), sample.title);
    assert.equal(sample.evidence.length, linesOfEvidenceOnThePage, "the card is as tall as the one on the page");
    for (const { seen, services = [] } of sample.evidence) {
      assert.ok(linesOfTheCore.has(seen), seen);
      assert.deepEqual(services.filter((name) => !listedServices.includes(name)), []);
    }
    assert.ok(usesOfTheCore.has(sample.use.split(" for ")[0]), sample.use);
  }
});

test("the sample of camera and microphone states them in lines the core writes, under the headings and the words of the report page", () => {
  const scenarios = readdirSync(SCENARIOS).map((file) => readFileSync(new URL(file, SCENARIOS), "utf8"));
  const reportPage = readFileSync(new URL("../report/index.html", import.meta.url), "utf8");
  const cameraAndMicrophoneFinding = reportPage.match(/<template id="camera-and-microphone-finding">(.*?)<\/template>/s)[1];
  assert.equal(samplesOfCameraAndMicrophone.length, 1);
  for (const { appName, cameraAndMicrophone, finding } of samplesOfCameraAndMicrophone) {
    assert.equal(finding, undefined, "the level of the camera and microphone part is no finding of an app");
    for (const words of ["Camera and microphone", "Only you see this", "Worth knowing"]) {
      assert.ok(cameraAndMicrophoneFinding.includes(`>${words}<`), words);
    }
    const stated = { cameraAndMicrophone: { cameras: cameraAndMicrophone.lines, soundInputs: [{ app: appName, lines: cameraAndMicrophone.lines }], programsByName: [] } };
    const headingsOfTheReportPage = cameraAndMicrophoneGroups(stated).map((group) => group.of);
    for (const { of, seen } of cameraAndMicrophone.lines) {
      assert.ok(scenarios.some((scenario) => scenario.includes(JSON.stringify(seen))), seen);
      assert.ok(headingsOfTheReportPage.includes(of), of);
    }
  }
});

test("the sample of camera and microphone is at the level the core gives what its lines state, in the label the core writes", () => {
  const stated = readdirSync(SCENARIOS)
    .map((file) => JSON.parse(readFileSync(new URL(file, SCENARIOS), "utf8")).expect.sessionReport?.cameraAndMicrophone)
    .filter((part) => part !== undefined && part.programsByName.length === 0);
  const [{ cameraAndMicrophone }] = samplesOfCameraAndMicrophone;
  const [softwareCamera, cameraBesideTheBuiltInOne, softwareMicrophone] = cameraAndMicrophone.lines.map(({ seen }) => seen);
  const states = (part, seen) => [...part.cameras, ...part.soundInputs.flatMap(({ lines }) => lines)].some((line) => line.seen === seen);
  const forEachConditionOfTheSample = [
    stated.filter((part) => states(part, softwareCamera) && states(part, softwareMicrophone)),
    stated.filter((part) => states(part, cameraBesideTheBuiltInOne)),
  ];
  for (const scenarios of forEachConditionOfTheSample) {
    assert.ok(scenarios.length > 0);
    for (const part of scenarios) {
      assert.equal(part.finding.level, cameraAndMicrophone.finding.level);
    }
  }
  assert.equal(forEachConditionOfTheSample[0][0].finding.softwareDevices, cameraAndMicrophone.finding.softwareDevices);
  const labelsOfTheCore = sharedFormatFixture("report-cases.json")
    .map((one) => one.set?.["/cameraAndMicrophone/finding"])
    .filter((finding) => finding !== undefined && finding !== null);
  assert.ok(labelsOfTheCore.some(({ level, label }) => level === cameraAndMicrophone.finding.level && label === cameraAndMicrophone.finding.label));
  assert.equal(PILL_STYLE_OF_LEVEL[cameraAndMicrophone.finding.level], "look");
});

test("the apps a sample found nothing of are three, in uses the core writes", () => {
  for (const sample of SAMPLES.slice(1)) {
    assert.equal(sample.appsWithNothingFound.length, 3);
    for (const { use } of sample.appsWithNothingFound) {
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
