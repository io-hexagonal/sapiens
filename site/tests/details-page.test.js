// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { PILL_STYLE_OF_LEVEL } from "../assets/evidence-wording.js";
import { OTHER_SOFTWARE_DEVICES, readingHelpOfCameraAndMicrophone } from "../assets/reading-help.js";
import { sharedWordingFixture } from "./shared-fixtures.js";
import { wordsNeverSaidOfDevicesIn } from "./words-never-said-of-devices.js";

const DETAILS_PAGE = readFileSync(new URL("../details/index.html", import.meta.url), "utf8");
const CORE = new URL("../../core/crates/sapiens-domain/src/", import.meta.url);
const SCENARIOS = new URL("../../core/fixtures/scenarios/", import.meta.url);

const section = DETAILS_PAGE.match(/<section class="section" id="camera-and-microphone">(.*?)<\/section>/s)[1];
const chipRows = Array.from(section.matchAll(/<tr><td><span class="pill (\w+)">([^<]+)<\/span><\/td><td>([^<]+)<\/td><\/tr>/g), ([, style, label, raisedBy]) => ({ style, label, raisedBy }));
const neverRaisesAChip = section.match(/<h3>What never raises a chip<\/h3>\s*<ul class="plain-list">(.*?)<\/ul>/s)[1];

function sourceOfTheCore(path) {
  return readFileSync(new URL(path, CORE), "utf8");
}

function labelsOfTheCore() {
  const source = sourceOfTheCore("camera_and_microphone.rs");
  const labels = Array.from(source.matchAll(/CameraAndMicrophoneLevel::(\w+) => "([^"]+)"/g), ([, variant, label]) => [variant[0].toLowerCase() + variant.slice(1), label]);
  assert.equal(labels.length, 3, "the core no longer gives each level its label as this test reads it");
  return new Map(labels);
}

function secondsBeforeADeviceIsStated() {
  const value = sourceOfTheCore("judge/devices.rs").match(/^const SHORTEST_STATED_DEVICE_SECONDS: u32 = (\d+);$/m);
  assert.ok(value, "judge/devices.rs no longer holds SHORTEST_STATED_DEVICE_SECONDS, which the details page states");
  return Number(value[1]);
}

function levelTheCoreGives(scenario) {
  const { expect } = JSON.parse(readFileSync(new URL(`${scenario}.json`, SCENARIOS), "utf8"));
  return expect.sessionReport.cameraAndMicrophone.finding?.level ?? null;
}

test("the details page shows each chip of the camera and microphone part in the label and the style of its level, least serious first", () => {
  const labels = labelsOfTheCore();
  const levels = ["softwareDeviceUse", "suspected", "alteredCameraOrVoice"];
  assert.deepEqual([...labels.keys()].sort(), [...levels].sort());
  assert.deepEqual(
    chipRows.map(({ style, label }) => ({ style, label })),
    levels.map((level) => ({ style: PILL_STYLE_OF_LEVEL[level], label: labels.get(level) })),
  );
});

test("what the details page says raises a chip, or never raises one, is what the core gives the scenarios that state it", () => {
  const said = [
    { of: "softwareDeviceUse", says: "One kind of software device was on", scenario: "call-with-a-software-microphone" },
    { of: "suspected", says: "A software camera and a software microphone in the same session", scenario: "call-on-a-software-camera-and-a-software-microphone" },
    { of: "suspected", says: "a software camera on at the same time as the built-in one", scenario: "software-camera-behind-the-call" },
    { of: "alteredCameraOrVoice", says: "Either of those, and an app that used the microphone under the name of a known program made to change a face or a voice", scenario: "software-camera-and-microphone-beside-a-voice-changer" },
    { of: null, says: "The built-in camera and microphone", scenario: "call-on-the-built-in-camera-and-microphone" },
    { of: null, says: "A device whose kind or maker could not be read", scenario: "sound-inputs-of-an-app-unreadable" },
    { of: null, says: "A device listed as both a microphone and a speaker beside another microphone", scenario: "call-app-that-plays-into-a-software-device" },
    { of: null, says: "A program matched by its name, with no software device on", scenario: "voice-changer-holding-the-microphone" },
  ];
  const labels = labelsOfTheCore();
  for (const { of, says, scenario } of said) {
    assert.equal(levelTheCoreGives(scenario), of, scenario);
    const where = of === null ? neverRaisesAChip : chipRows.find((row) => row.label === labels.get(of)).raisedBy;
    assert.ok(where.includes(says), says);
  }
  assert.ok(readdirSync(SCENARIOS).length > said.length);
});

test("the details page states how long a device is on before it is stated, as the core holds it", () => {
  const seconds = secondsBeforeADeviceIsStated();
  const durations = Array.from(section.matchAll(/(\d+) seconds/g), ([, stated]) => Number(stated));
  assert.equal(durations.length, 2);
  assert.deepEqual(new Set(durations), new Set([seconds]));
  assert.ok(neverRaisesAChip.includes(`on for less than ${seconds} seconds`));
});

test("the details page says what else is a software device and what the report page asks, in the words of the core and the report page", () => {
  const { camera, microphone } = sharedWordingFixture("software-devices.json").whatElseIsASoftwareDevice;
  assert.ok(section.includes(`${camera} ${microphone}`));
  assert.ok(section.includes(OTHER_SOFTWARE_DEVICES));
  for (const level of ["suspected", "alteredCameraOrVoice"]) {
    const { question } = readingHelpOfCameraAndMicrophone({ level, softwareDevices: "cameraAndMicrophone" });
    assert.ok(section.includes(`At the other two, it says: "${question}"`), level);
  }
  for (const softwareDevices of ["camera", "microphone"]) {
    const { question } = readingHelpOfCameraAndMicrophone({ level: "softwareDeviceUse", softwareDevices });
    const asked = question.replace(`Ask what the software ${softwareDevices} is`, "it asks what the software device is");
    assert.ok(section.includes(`At the first chip, ${asked}`), softwareDevices);
  }
});

test("the details page says that no picture and no sound is read, that only the interviewer sees the part, and never says a word kept from devices", () => {
  assert.match(section, /It never opens a camera or a microphone, so no picture and no sound is read\./);
  assert.match(section, /Only the interviewer sees this part and its chip/);
  assert.match(section, /leans on a name match/);
  assert.match(section, /also fits streamers and audio software/);
  assert.deepEqual(wordsNeverSaidOfDevicesIn(section), []);
});

test("every inner page shows the byline of the home page beside its wordmark", () => {
  const home = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  const byline = home.match(/<p class="lockup"><img class="wordmark"[^>]*><span class="by">([^<]+)<\/span><\/p>/)[1];
  for (const page of ["details", "invite", "join", "report"]) {
    const text = readFileSync(new URL(`../${page}/index.html`, import.meta.url), "utf8");
    const masthead = text.match(/<header class="masthead">(.*?)<\/header>/s)[1];
    assert.match(masthead, new RegExp(`<p class="lockup"><a class="masthead-home" href="\\.\\./"><img class="wordmark"[^>]*></a><span class="by">${byline.replaceAll(".", "\\.")}</span></p>`), page);
  }
});
