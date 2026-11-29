// SPDX-License-Identifier: AGPL-3.0-only
import { clockTime, dayInWords, timeZoneName } from "./local-time.js";
import { policyInWords } from "./policy.js";
import { FINDING_LEVELS_LEAST_SERIOUS_FIRST } from "./report.js";

const SECONDS_IN_A_MINUTE = 60;
const SECONDS_IN_AN_HOUR = 3600;

const HOW_THE_SESSION_ENDED = { schedule: "It ended on schedule.", candidate: "The candidate ended it." };

export function durationInWords(seconds) {
  const { hours, minutes, remainingSeconds } = hoursMinutesAndSeconds(seconds);
  if (hours > 0) {
    return `${hours}h ${twoDigits(minutes)}m`;
  }
  if (minutes > 0) {
    return `${minutes}m ${twoDigits(remainingSeconds)}s`;
  }
  return `${remainingSeconds}s`;
}

export function offsetFromStart(seconds) {
  const { hours, minutes, remainingSeconds } = hoursMinutesAndSeconds(seconds);
  return hours > 0
    ? `${hours}:${twoDigits(minutes)}:${twoDigits(remainingSeconds)}`
    : `${minutes}:${twoDigits(remainingSeconds)}`;
}

export function coverageInWords(session, place = {}) {
  const start = new Date(session.startedAt);
  const end = new Date(session.endedAt);
  const fromStartToEnd = `${clockTime(start, place)} to ${clockTime(end, place)} (${timeZoneName(start, place)})`;
  return `${fromStartToEnd}. ${durationInWords(session.secondsCovered)} observed. ${HOW_THE_SESSION_ENDED[session.endedBy]}`;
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

export function sealInWords(report, isSealed) {
  if (isSealed) {
    return {
      statement: "Opened unchanged.",
      meaning:
        "This report was sealed for this invitation and opened with your reading key. Nothing in it has changed since it was sealed. The seal does not show which program wrote it.",
    };
  }
  return {
    statement: "Not sealed.",
    meaning: report.session.isRehearsal
      ? "A rehearsal is saved as plain text, so nothing shows that this one is unchanged."
      : "The report of a session arrives sealed. This one is plain text, which anyone can write or change, so nothing shows that it is unchanged or who wrote it.",
  };
}

export function writtenByInWords(report) {
  return `The app that wrote it says it is Sapiens ${report.writtenBy.version}, build ${report.writtenBy.build}. That is the app's own statement, and nothing here confirms it.`;
}

export function hasNoFindings(report) {
  return report.apps.every((app) => app.finding === null);
}

export function useInWords(app) {
  return [...useOverTheSessionInWords(app), useAtTheEndInWords(app)].join(". ");
}

export function useOverTheSessionInWords(app) {
  const timeInEachKindOfUse = app.secondsByUsage
    .filter((entry) => entry.seconds > 0)
    .map((entry) => `${entry.label} for ${durationInWords(entry.seconds)}`);
  const timeOnTheMicrophone = app.microphoneSeconds > 0 ? [`Used the microphone for ${durationInWords(app.microphoneSeconds)}`] : [];
  return [...timeInEachKindOfUse, ...timeOnTheMicrophone];
}

export function useAtTheEndInWords(app) {
  return `${app.usageAtTheEndLabel} when the session ended`;
}

export function appsWithAFinding(report) {
  return report.apps
    .filter((app) => app.finding !== null)
    .sort((one, other) => seriousness(other.finding) - seriousness(one.finding));
}

export function appsWithoutAFinding(report) {
  return report.apps.filter((app) => app.finding === null);
}

export function partsOfTheOperatingSystemLeftOutInWords(report) {
  const count = report.partsOfTheOperatingSystemLeftOut;
  if (count === 0) {
    return null;
  }
  const parts = count === 1 ? "1 part" : `${count} parts`;
  return `Not listed: ${parts} of the operating system that only ran in the background and did nothing that bears on a finding.`;
}

export function focusLanes(report) {
  const sessionSeconds = Math.max(report.session.secondsCovered, ...report.timeline.map((stretch) => stretch.toSecond));
  const lanesByApp = new Map();
  for (const stretch of report.timeline) {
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

export function stretchesInWords(lane) {
  const stretches = lane.stretches.map((stretch) => `${offsetFromStart(stretch.fromSecond)} to ${offsetFromStart(stretch.toSecond)}`);
  return `${lane.app} was in front from ${stretches.join(", and from ")}.`;
}

function hoursMinutesAndSeconds(seconds) {
  return {
    hours: Math.floor(seconds / SECONDS_IN_AN_HOUR),
    minutes: Math.floor((seconds % SECONDS_IN_AN_HOUR) / SECONDS_IN_A_MINUTE),
    remainingSeconds: seconds % SECONDS_IN_A_MINUTE,
  };
}

function seriousness(finding) {
  return FINDING_LEVELS_LEAST_SERIOUS_FIRST.indexOf(finding.level);
}

function twoDigits(number) {
  return String(number).padStart(2, "0");
}
