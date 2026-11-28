// SPDX-License-Identifier: AGPL-3.0-only
import { dayInWords } from "./local-time.js";
import { policyInWords } from "./policy.js";
import { FINDING_LEVELS_LEAST_SERIOUS_FIRST } from "./report.js";

const SECONDS_IN_A_MINUTE = 60;
const SECONDS_IN_AN_HOUR = 3600;

export function durationInWords(seconds) {
  const hours = Math.floor(seconds / SECONDS_IN_AN_HOUR);
  const minutes = Math.floor((seconds % SECONDS_IN_AN_HOUR) / SECONDS_IN_A_MINUTE);
  const remainingSeconds = seconds % SECONDS_IN_A_MINUTE;
  if (hours > 0) {
    return `${hours}h ${twoDigits(minutes)}m ${twoDigits(remainingSeconds)}s`;
  }
  if (minutes > 0) {
    return `${minutes}m ${twoDigits(remainingSeconds)}s`;
  }
  return `${remainingSeconds}s`;
}

export function offsetFromStart(seconds) {
  const hours = Math.floor(seconds / SECONDS_IN_AN_HOUR);
  const minutes = Math.floor((seconds % SECONDS_IN_AN_HOUR) / SECONDS_IN_A_MINUTE);
  const remainingSeconds = twoDigits(seconds % SECONDS_IN_A_MINUTE);
  return hours > 0 ? `${hours}:${twoDigits(minutes)}:${remainingSeconds}` : `${minutes}:${remainingSeconds}`;
}

export function titleOfReport(report) {
  return report.invitation === null ? "A session with no invitation" : report.invitation.title;
}

export function summaryOfReport(report, place = {}) {
  const day = dayInWords(new Date(report.session.startedAt), place);
  if (report.invitation === null) {
    return `${day}. There was no invitation, so there is no policy to compare it with.`;
  }
  return `${report.invitation.company}. ${day}. ${policyInWords(report.invitation.policy)}`;
}

export function hasNoFindings(report) {
  return report.apps.every((app) => app.finding === null);
}

export function useInWords(app) {
  const seconds = secondsInCurrentUse(app);
  const use = seconds === null ? app.usageLabel : `${app.usageLabel} for ${durationInWords(seconds)}`;
  return app.microphoneSeconds > 0 ? `${use}. Used the microphone for ${durationInWords(app.microphoneSeconds)}` : use;
}

export function appsWithAFinding(report) {
  return report.apps
    .filter((app) => app.finding !== null)
    .sort((one, other) => seriousness(other.finding) - seriousness(one.finding));
}

export function appsWithoutAFinding(report) {
  return report.apps.filter((app) => app.finding === null);
}

function secondsInCurrentUse(app) {
  const current = app.secondsByUsage.find((entry) => entry.usage === app.usage);
  return current === undefined ? null : current.seconds;
}

export function focusLanes(report) {
  const stretches = report.timeline.filter((stretch) => stretch.toSecond > stretch.fromSecond);
  const sessionSeconds = Math.max(report.session.secondsCovered, ...stretches.map((stretch) => stretch.toSecond));
  const lanesByApp = new Map();
  for (const stretch of stretches) {
    const lane = lanesByApp.get(stretch.app) ?? { app: stretch.app, secondsInFocus: 0, stretches: [] };
    lane.secondsInFocus += stretch.toSecond - stretch.fromSecond;
    lane.stretches.push({
      fromSecond: stretch.fromSecond,
      toSecond: stretch.toSecond,
      startShare: stretch.fromSecond / sessionSeconds,
      widthShare: (stretch.toSecond - stretch.fromSecond) / sessionSeconds,
    });
    lanesByApp.set(stretch.app, lane);
  }
  return [...lanesByApp.values()];
}

function seriousness(finding) {
  return FINDING_LEVELS_LEAST_SERIOUS_FIRST.indexOf(finding.level);
}

function twoDigits(number) {
  return String(number).padStart(2, "0");
}
