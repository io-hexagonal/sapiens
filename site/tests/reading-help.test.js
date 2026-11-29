// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { OTHER_SOFTWARE_DEVICES, readingHelp, readingHelpOfCameraAndMicrophone } from "../assets/reading-help.js";
import { CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST, KINDS_OF_SOFTWARE_DEVICE_STATED } from "../assets/report.js";
import { sampleFinding, sampleReport } from "./samples.js";
import { sharedWordingFixture } from "./shared-fixtures.js";
import { wordsNeverSaidOfDevicesIn } from "./words-never-said-of-devices.js";

function helpFor({ level, isWithinPolicy, policy }) {
  return readingHelp({ appName: "Helper", finding: sampleFinding({ level, isWithinPolicy }), policy });
}

test("AI use outside a policy that does not allow it is said to be outside, if it is what it looks like", () => {
  const help = helpFor({ level: "aiUse", isWithinPolicy: false, policy: "notAllowed" });
  assert.equal(help.comparison, "Your policy does not allow AI tools, so this is outside it if it is what it looks like.");
  assert.equal(help.question, "Ask what Helper is and what it was for.");
});

test("AI use within a policy that allows disclosed tools is to be compared with what was disclosed", () => {
  const help = helpFor({ level: "aiUse", isWithinPolicy: true, policy: "allowedIfDisclosed" });
  assert.match(help.comparison, /within it\. Compare it with what the candidate told you\.$/);
  assert.equal(help.question, "Ask which AI tools were used, and whether Helper was one of them.");
});

test("AI use within a policy that allows AI tools is said to be within it", () => {
  assert.equal(helpFor({ level: "aiUse", isWithinPolicy: true, policy: "allowed" }).comparison, "Your policy allows AI tools, so this is within it.");
});

test("a tool kept out of sight is said to be outside every policy", () => {
  for (const level of ["suspected", "hiddenAssistant"]) {
    for (const policy of ["notAllowed", "allowedIfDisclosed", "allowed"]) {
      assert.match(helpFor({ level, isWithinPolicy: false, policy }).comparison, /never within policy/, `${level} ${policy}`);
    }
  }
});

test("every reading says that a finding is evidence and not proof", () => {
  assert.match(helpFor({ level: "aiUse", isWithinPolicy: true, policy: "allowed" }).limits, /^It is evidence, not proof/);
});

function helpOfCameraAndMicrophoneFor(level, softwareDevices) {
  return readingHelpOfCameraAndMicrophone({ ...sampleReport().cameraAndMicrophone.finding, level, softwareDevices });
}

test("a software device in use is asked about by the kind of device the lines state", () => {
  assert.equal(helpOfCameraAndMicrophoneFor("softwareDeviceUse", "camera").question, "Ask what the software camera is and what it was for.");
  assert.equal(helpOfCameraAndMicrophoneFor("softwareDeviceUse", "microphone").question, "Ask what the software microphone is and what it was for.");
  assert.equal(
    helpOfCameraAndMicrophoneFor("softwareDeviceUse", "cameraAndMicrophone").question,
    "Ask what the software camera or microphone is and what it was for.",
  );
});

test("a camera and microphone part worth a closer look, or higher, asks for the built-in camera and microphone, whatever the devices stated", () => {
  for (const level of CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST.filter((level) => level !== "softwareDeviceUse")) {
    for (const softwareDevices of KINDS_OF_SOFTWARE_DEVICE_STATED) {
      assert.equal(
        helpOfCameraAndMicrophoneFor(level, softwareDevices).question,
        "Ask them to switch to the built-in camera and microphone, and see whether the picture and the voice stay the same.",
        `${level} ${softwareDevices}`,
      );
    }
  }
});

test("every level of the camera and microphone part says what else is a software device", () => {
  const whatElse = sharedWordingFixture("software-devices.json").whatElseIsASoftwareDevice;
  assert.equal(OTHER_SOFTWARE_DEVICES, `${whatElse.camera} ${whatElse.microphone}`);
  for (const level of CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST) {
    assert.equal(helpOfCameraAndMicrophoneFor(level, "camera").worthKnowing, OTHER_SOFTWARE_DEVICES, level);
  }
});

test("what is said under the camera and microphone part uses none of the words this project keeps out", () => {
  const everythingSaid = CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST.flatMap((level) =>
    KINDS_OF_SOFTWARE_DEVICE_STATED.flatMap((softwareDevices) => Object.values(helpOfCameraAndMicrophoneFor(level, softwareDevices))),
  );
  for (const sentence of everythingSaid) {
    assert.deepEqual(wordsNeverSaidOfDevicesIn(sentence), [], sentence);
  }
});
