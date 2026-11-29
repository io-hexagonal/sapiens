// SPDX-License-Identifier: AGPL-3.0-only
import { EVIDENCE_IS_NOT_PROOF } from "./evidence-wording.js";

const WITHIN_POLICY_IN_WORDS = {
  allowedIfDisclosed: "Your policy allows AI tools that were disclosed, so this is within it. Compare it with what the candidate told you.",
  allowed: "Your policy allows AI tools, so this is within it.",
};

const AI_USE_OUTSIDE_POLICY = "Your policy does not allow AI tools, so this is outside it if it is what it looks like.";
const A_TOOL_KEPT_OUT_OF_SIGHT = "A tool kept out of sight is never within policy, so this is outside yours if it is what it looks like.";

const SOFTWARE_DEVICES_IN_WORDS = {
  camera: "the software camera",
  microphone: "the software microphone",
  cameraAndMicrophone: "the software camera or microphone",
};

const ASK_FOR_THE_BUILT_IN_CAMERA_AND_MICROPHONE =
  "Ask them to switch to the built-in camera and microphone, and see whether the picture and the voice stay the same.";
export const OTHER_SOFTWARE_DEVICES =
  "Presenter tools, background tools and a phone used as a webcam are software cameras too. Noise removal, mixers and recording tools are software microphones too.";

export function readingHelp({ appName, finding, policy }) {
  return {
    comparison: comparisonWithPolicy(finding, policy),
    limits: EVIDENCE_IS_NOT_PROOF,
    question: questionToAsk(appName, finding, policy),
  };
}

export function readingHelpOfCameraAndMicrophone(finding) {
  return {
    question: questionToAskOfCameraAndMicrophone(finding),
    worthKnowing: OTHER_SOFTWARE_DEVICES,
  };
}

function comparisonWithPolicy(finding, policy) {
  if (finding.isWithinPolicy) {
    return WITHIN_POLICY_IN_WORDS[policy];
  }
  return finding.level === "aiUse" ? AI_USE_OUTSIDE_POLICY : A_TOOL_KEPT_OUT_OF_SIGHT;
}

function questionToAsk(appName, finding, policy) {
  if (finding.isWithinPolicy && policy === "allowedIfDisclosed") {
    return `Ask which AI tools were used, and whether ${appName} was one of them.`;
  }
  return `Ask what ${appName} is and what it was for.`;
}

function questionToAskOfCameraAndMicrophone(finding) {
  if (finding.level === "softwareDeviceUse") {
    return `Ask what ${SOFTWARE_DEVICES_IN_WORDS[finding.softwareDevices]} is and what it was for.`;
  }
  return ASK_FOR_THE_BUILT_IN_CAMERA_AND_MICROPHONE;
}
