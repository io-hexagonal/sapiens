// SPDX-License-Identifier: AGPL-3.0-only
import { invitationShape } from "./invitation.js";
import { isWithinPolicy } from "./policy.js";
import { readStrictJson } from "./strict-json.js";
import { countOfSeconds, exactly, isJsonObject, listOf, nullOr, objectWith, oneOf, text, trueOrFalse, utcTimestamp } from "./shape.js";

export const REPORT_VERSION = 1;
const WAYS_A_SESSION_ENDS = ["schedule", "candidate"];
const KINDS_OF_USE = ["activeUse", "passiveUse", "background", "idle"];
export const FINDING_LEVELS_LEAST_SERIOUS_FIRST = ["aiUse", "suspected", "hiddenAssistant"];

const kindOfUse = oneOf(KINDS_OF_USE);

const sessionShape = objectWith({
  startedAt: utcTimestamp(),
  endedAt: utcTimestamp(),
  endedBy: oneOf(WAYS_A_SESSION_ENDS),
  isRehearsal: trueOrFalse(),
  secondsCovered: countOfSeconds(),
});

const notCoveredShape = objectWith({
  what: text(),
  detail: text(),
});

const evidenceShape = objectWith({
  seen: text(),
  measure: nullOr(text()),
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
  seconds: countOfSeconds(),
});

const appShape = objectWith({
  name: text(),
  usage: kindOfUse,
  usageLabel: text(),
  secondsByUsage: listOf(secondsInOneKindOfUseShape),
  microphoneSeconds: countOfSeconds(),
  finding: nullOr(findingShape),
});

const stretchOfFocusShape = objectWith({
  app: text(),
  fromSecond: countOfSeconds(),
  toSecond: countOfSeconds(),
});

const reportShape = objectWith({
  version: exactly(REPORT_VERSION),
  invitation: nullOr(invitationShape),
  session: sessionShape,
  notCovered: listOf(notCoveredShape),
  apps: listOf(appShape),
  timeline: listOf(stretchOfFocusShape),
});

export function problemsWithReport(value) {
  const problemsWithItsShape = reportShape(value, "report");
  return problemsWithItsShape.length === 0 ? findingsThePolicyTablePlacesDifferently(value) : problemsWithItsShape;
}

export function readReport(fileText) {
  const { value, problems: problemsWithHowItIsWritten } = readStrictJson(fileText);
  if (value === undefined) {
    return refused("notJson");
  }
  if (isJsonObject(value) && Object.hasOwn(value, "version") && value.version !== REPORT_VERSION) {
    return refused("unknownVersion");
  }
  const problems = [...problemsWithHowItIsWritten, ...problemsWithReport(value)];
  return problems.length === 0 ? { report: value, refusal: null } : refused("invalid", problems);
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

function refused(reason, problems = []) {
  return { report: null, refusal: { reason, problems } };
}
