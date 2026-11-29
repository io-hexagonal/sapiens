// SPDX-License-Identifier: AGPL-3.0-only
import { iconDataUrl } from "./app-icon.js";
import { invitationShape } from "./invitation.js";
import { isWithinPolicy } from "./policy.js";
import { readStrictJson } from "./strict-json.js";
import { countOfSeconds, exactly, isJsonObject, listOf, nullOr, objectWith, oneOf, text, textMatching, trueOrFalse, utcTimestamp, wholeNumberBetween } from "./shape.js";

const FIRST_REPORT_VERSION = 1;
const REPORT_VERSION_WITH_CAMERA_AND_MICROPHONE = 2;
const REPORT_VERSION_WITH_THE_LEVEL_OF_CAMERA_AND_MICROPHONE = 3;
const REPORT_VERSIONS_THIS_PAGE_READS = [FIRST_REPORT_VERSION, REPORT_VERSION_WITH_CAMERA_AND_MICROPHONE, REPORT_VERSION_WITH_THE_LEVEL_OF_CAMERA_AND_MICROPHONE];
const MOST_SECONDS_THIS_PAGE_COUNTS_EXACTLY = Number.MAX_SAFE_INTEGER;
const MOST_SECONDS_OF_ONE_APP = 2 ** 32 - 1;
const MOST_APPS_COUNTED = 2 ** 32 - 1;
const WAYS_A_SESSION_ENDS = ["schedule", "candidate"];
const KINDS_OF_USE = ["activeUse", "passiveUse", "background", "idle"];
const VERSION_OR_BUILD = /^[A-Za-z0-9.+_-]{1,40}$/;
export const FINDING_LEVELS_LEAST_SERIOUS_FIRST = ["aiUse", "suspected", "hiddenAssistant"];
export const CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST = ["softwareDeviceUse", "suspected", "alteredCameraOrVoice"];
export const KINDS_OF_SOFTWARE_DEVICE_STATED = ["camera", "microphone", "cameraAndMicrophone"];

const kindOfUse = oneOf(KINDS_OF_USE);

const sessionShape = objectWith({
  startedAt: utcTimestamp(),
  endedAt: utcTimestamp(),
  endedBy: oneOf(WAYS_A_SESSION_ENDS),
  isRehearsal: trueOrFalse(),
  secondsCovered: countOfSeconds(MOST_SECONDS_THIS_PAGE_COUNTS_EXACTLY),
});

const versionOrBuild = textMatching(VERSION_OR_BUILD, "1 to 40 letters, digits, dots, hyphens, underscores or plus signs");

const writtenByShape = objectWith({
  version: versionOrBuild,
  build: versionOrBuild,
});

const notCoveredShape = objectWith({
  what: text(),
  detail: text(),
});

const evidenceShape = objectWith({
  seen: text(),
  measure: nullOr(text()),
  services: listOf(text()),
});

const findingShape = objectWith({
  level: oneOf(FINDING_LEVELS_LEAST_SERIOUS_FIRST),
  label: text(),
  isWithinPolicy: trueOrFalse(),
  evidence: listOf(evidenceShape),
});

const secondsInOneKindOfUseShape = objectWith({
  usage: kindOfUse,
  label: text(),
  seconds: countOfSeconds(MOST_SECONDS_OF_ONE_APP),
});

const appShape = objectWith({
  name: text(),
  icon: nullOr(iconDataUrl()),
  usageAtTheEnd: kindOfUse,
  usageAtTheEndLabel: text(),
  secondsByUsage: listOf(secondsInOneKindOfUseShape),
  microphoneSeconds: countOfSeconds(MOST_SECONDS_OF_ONE_APP),
  finding: nullOr(findingShape),
});

const stretchOfFocusShape = objectWith({
  app: text(),
  fromSecond: countOfSeconds(MOST_SECONDS_THIS_PAGE_COUNTS_EXACTLY),
  toSecond: countOfSeconds(MOST_SECONDS_THIS_PAGE_COUNTS_EXACTLY),
});

const deviceLineShape = objectWith({
  seen: text(),
  measure: nullOr(text()),
  note: nullOr(text()),
});

const linesOfAnAppShape = objectWith({
  app: text(),
  lines: listOf(deviceLineShape),
});

const cameraAndMicrophoneFindingShape = objectWith({
  level: oneOf(CAMERA_AND_MICROPHONE_LEVELS_LEAST_SERIOUS_FIRST),
  label: text(),
  softwareDevices: oneOf(KINDS_OF_SOFTWARE_DEVICE_STATED),
});

const linesOfCameraAndMicrophone = {
  cameras: listOf(deviceLineShape),
  soundInputs: listOf(linesOfAnAppShape),
  programsByName: listOf(linesOfAnAppShape),
};

const cameraAndMicrophoneShape = objectWith(linesOfCameraAndMicrophone);

const cameraAndMicrophoneShapeWithItsFinding = objectWith({
  ...linesOfCameraAndMicrophone,
  finding: nullOr(cameraAndMicrophoneFindingShape),
});

const fieldsOfEveryVersion = {
  invitation: nullOr(invitationShape),
  session: sessionShape,
  writtenBy: writtenByShape,
  notCovered: listOf(notCoveredShape),
  apps: listOf(appShape),
  partsOfTheOperatingSystemLeftOut: wholeNumberBetween(0, MOST_APPS_COUNTED),
  timeline: listOf(stretchOfFocusShape),
};

const firstReportShape = objectWith({
  version: exactly(FIRST_REPORT_VERSION),
  ...fieldsOfEveryVersion,
});

const reportShapeWithCameraAndMicrophone = objectWith({
  version: exactly(REPORT_VERSION_WITH_CAMERA_AND_MICROPHONE),
  ...fieldsOfEveryVersion,
  cameraAndMicrophone: cameraAndMicrophoneShape,
});

const reportShapeWithTheLevelOfCameraAndMicrophone = objectWith({
  version: exactly(REPORT_VERSION_WITH_THE_LEVEL_OF_CAMERA_AND_MICROPHONE),
  ...fieldsOfEveryVersion,
  cameraAndMicrophone: cameraAndMicrophoneShapeWithItsFinding,
});

const REPORT_SHAPE_OF_VERSION = new Map([
  [FIRST_REPORT_VERSION, firstReportShape],
  [REPORT_VERSION_WITH_CAMERA_AND_MICROPHONE, reportShapeWithCameraAndMicrophone],
  [REPORT_VERSION_WITH_THE_LEVEL_OF_CAMERA_AND_MICROPHONE, reportShapeWithTheLevelOfCameraAndMicrophone],
]);

function reportShape(value, path) {
  const shapeOfItsVersion = isJsonObject(value) ? REPORT_SHAPE_OF_VERSION.get(value.version) : undefined;
  return (shapeOfItsVersion ?? reportShapeWithTheLevelOfCameraAndMicrophone)(value, path);
}

export function problemsWithReport(value) {
  const problemsWithItsShape = reportShape(value, "report");
  if (problemsWithItsShape.length > 0) {
    return problemsWithItsShape;
  }
  return [
    ...invitationMissingOutsideARehearsal(value),
    ...findingsInARehearsal(value),
    ...stretchesWithoutLength(value),
    ...findingsThePolicyTablePlacesDifferently(value),
    ...evidenceMeasuredTwice(value),
    ...iconsWithoutAFinding(value),
    ...cameraOrMicrophoneLinesInARehearsal(value),
  ];
}

export const REFUSAL_OF_AN_UNREADABLE_REPORT = Object.freeze(refused("unreadable"));

export function readReport(fileText) {
  const { value, problems: problemsWithHowItIsWritten } = readStrictJson(fileText);
  if (value === undefined) {
    return refused("unreadable");
  }
  if (isJsonObject(value) && Object.hasOwn(value, "version") && !REPORT_VERSIONS_THIS_PAGE_READS.includes(value.version)) {
    return refused("unknownVersion");
  }
  const problems = [...problemsWithHowItIsWritten, ...problemsWithReport(value)];
  return problems.length === 0 ? { report: value, refusal: null } : refused("invalid", problems);
}

function invitationMissingOutsideARehearsal(report) {
  return report.invitation === null && !report.session.isRehearsal
    ? ["report.invitation must be an invitation, because only a rehearsal runs without one."]
    : [];
}

function findingsInARehearsal(report) {
  return report.apps.flatMap((app, index) =>
    report.session.isRehearsal && app.finding !== null
      ? [`report.apps[${index}].finding must be null, because the report of a rehearsal carries no finding.`]
      : [],
  );
}

function stretchesWithoutLength(report) {
  return report.timeline.flatMap((stretch, index) =>
    stretch.toSecond > stretch.fromSecond ? [] : [`report.timeline[${index}].toSecond must be more than fromSecond.`],
  );
}

function findingsThePolicyTablePlacesDifferently(report) {
  const policy = report.invitation === null ? null : report.invitation.policy;
  return report.apps.flatMap((app, index) => {
    if (app.finding === null) {
      return [];
    }
    const placeInTheTable = isWithinPolicy(app.finding.level, policy);
    return app.finding.isWithinPolicy === placeInTheTable
      ? []
      : [`report.apps[${index}].finding.isWithinPolicy must be ${placeInTheTable}, by the policy table.`];
  });
}

function evidenceMeasuredTwice(report) {
  return report.apps.flatMap((app, appIndex) =>
    (app.finding?.evidence ?? []).flatMap((line, lineIndex) =>
      line.measure !== null && line.services.length > 0
        ? [`report.apps[${appIndex}].finding.evidence[${lineIndex}] must have a measure or name services, never both.`]
        : [],
    ),
  );
}

function iconsWithoutAFinding(report) {
  return report.apps.flatMap((app, index) =>
    app.icon !== null && app.finding === null ? [`report.apps[${index}].icon must be null, because only an app with a finding carries its icon.`] : [],
  );
}

function cameraOrMicrophoneLinesInARehearsal(report) {
  const stated = cameraAndMicrophoneOf(report);
  const statesSomething =
    stated !== null &&
    (stated.cameras.length > 0 || stated.soundInputs.length > 0 || stated.programsByName.length > 0 || cameraAndMicrophoneFindingOf(report) !== null);
  return report.session.isRehearsal && statesSomething
    ? ["report.cameraAndMicrophone must have no camera line, no sound input, no program by name and no finding, because the report of a rehearsal carries none."]
    : [];
}

export function cameraAndMicrophoneOf(report) {
  return report.version === FIRST_REPORT_VERSION ? null : report.cameraAndMicrophone;
}

export function cameraAndMicrophoneFindingOf(report) {
  return report.version === REPORT_VERSION_WITH_THE_LEVEL_OF_CAMERA_AND_MICROPHONE ? report.cameraAndMicrophone.finding : null;
}

function refused(reason, problems = []) {
  return { report: null, refusal: { reason, problems } };
}
