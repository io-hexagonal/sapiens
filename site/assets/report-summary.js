// SPDX-License-Identifier: AGPL-3.0-only
import { nameAsShown } from "./listed-ai-tools.js";
import { clockTime, dayInWords, endOfSession, sessionTimeInWords, timeZoneName } from "./local-time.js";
import { policyInWords } from "./policy.js";
import { FINDING_LEVELS_LEAST_SERIOUS_FIRST, cameraAndMicrophoneFindingOf, cameraAndMicrophoneOf } from "./report.js";

const SECONDS_IN_A_MINUTE = 60;
const SECONDS_IN_AN_HOUR = 3600;
const LEAST_SHARE_OF_THE_MINUTES_ASKED_FOR_NOT_TO_BE_SHORT = 0.5;
const ONE_INVITATION_CAN_START_SEVERAL_SESSIONS = "One invitation can start more than one session, so check that this is the session you were in.";

const MILLISECONDS_IN_A_SECOND = 1000;
const THE_END_IS_BEFORE_THE_START = "The end is earlier than the start, so the time on this computer was changed during the session.";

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
  const whatTheTimesShow = endsBeforeItStarted(session) ? `${fromStartToEnd}. ${THE_END_IS_BEFORE_THE_START}` : `${fromStartToEnd}.`;
  return `${whatTheTimesShow} ${durationInWords(session.secondsCovered)} observed. ${HOW_THE_SESSION_ENDED[session.endedBy]}`;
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

export function scheduleInWords(invitation, place = {}) {
  return `${sessionTimeInWords(invitation.startsAt, invitation.minutes, place)}. ${invitation.minutes} minutes asked for.`;
}

export function howTheSessionDiffersFromTheSchedule(report) {
  if (report.invitation === null || report.session.isRehearsal) {
    return null;
  }
  const { startsAt, minutes } = report.invitation;
  const scheduledStart = new Date(startsAt);
  const scheduledEnd = endOfSession(scheduledStart, minutes);
  const ranWithinTheSchedule = new Date(report.session.startedAt) < scheduledEnd && endByTheSecondsCoveredWhenTheTimesDisagree(report.session) > scheduledStart;
  if (!ranWithinTheSchedule) {
    return {
      statement: "Not at the scheduled time.",
      meaning: `No part of this session ran within the time the invitation set. ${ONE_INVITATION_CAN_START_SEVERAL_SESSIONS}`,
    };
  }
  const secondsAskedFor = minutes * SECONDS_IN_A_MINUTE;
  if (report.session.secondsCovered < secondsAskedFor * LEAST_SHARE_OF_THE_MINUTES_ASKED_FOR_NOT_TO_BE_SHORT) {
    return {
      statement: "Much shorter than scheduled.",
      meaning: `${durationInWords(report.session.secondsCovered)} were observed of the ${minutes} minutes the invitation asked for. ${ONE_INVITATION_CAN_START_SEVERAL_SESSIONS}`,
    };
  }
  return null;
}

export function sealInWords(report, isSealed, isOpenedWithAnotherKeyThanTheOneKept = false) {
  if (isSealed) {
    const unchanged = "Nothing in this report has changed since it was sealed for this invitation, and the invitation in it is the one you made.";
    return {
      statement: "Opened unchanged.",
      meaning: isOpenedWithAnotherKeyThanTheOneKept
        ? `${unchanged} It opened with the reading key you gave on this page, which is not the one this browser kept for this invitation.`
        : unchanged,
    };
  }
  return {
    statement: "Not sealed.",
    meaning: report.session.isRehearsal
      ? "A rehearsal is saved as plain text and carries no finding. It shows that Sapiens ran and what it did not cover, and nothing shows that it is unchanged."
      : "The report of a session arrives sealed. This one is plain text, which anyone can write or change, so nothing shows that it is unchanged or who wrote it.",
  };
}

export function writtenByInWords(report) {
  return `Written by Sapiens ${report.writtenBy.version}, build ${report.writtenBy.build}, as the app itself states. Nothing here confirms which app wrote it.`;
}

export function hasNoFindings(report) {
  return report.apps.every((app) => app.finding === null) && cameraAndMicrophoneFindingOf(report) === null;
}

export function usageInWords(app) {
  return [...usageOverTheSessionInWords(app), usageAtTheEndInWords(app)].join(". ");
}

export function usageOverTheSessionInWords(app) {
  const timeInEachKindOfUse = app.secondsByUsage
    .filter((entry) => entry.seconds > 0)
    .map((entry) => `${entry.label} for ${durationInWords(entry.seconds)}`);
  const timeOnTheMicrophone = app.microphoneSeconds > 0 ? [`Used the microphone for ${durationInWords(app.microphoneSeconds)}`] : [];
  return [...timeInEachKindOfUse, ...timeOnTheMicrophone];
}

export function usageAtTheEndInWords(app) {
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

export function cameraAndMicrophoneGroups(report) {
  const stated = cameraAndMicrophoneOf(report);
  if (stated === null) {
    return [];
  }
  const cameras = stated.cameras.length > 0 ? [{ of: "Cameras on this computer", lines: stated.cameras }] : [];
  const soundInputs = stated.soundInputs.map(({ app, lines }) => ({ of: `Microphone of ${nameAsShown(app)}`, lines }));
  const programsByName = stated.programsByName.map(({ app, lines }) => ({ of: `Programs by name: ${nameAsShown(app)}`, lines }));
  return [...cameras, ...soundInputs, ...programsByName];
}

export function cameraAndMicrophoneLines(report) {
  return cameraAndMicrophoneGroups(report).flatMap(({ of, lines }) => lines.map((line) => ({ of, ...line })));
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

function endsBeforeItStarted(session) {
  return new Date(session.endedAt) < new Date(session.startedAt);
}

function endByTheSecondsCoveredWhenTheTimesDisagree(session) {
  return endsBeforeItStarted(session)
    ? new Date(new Date(session.startedAt).getTime() + session.secondsCovered * MILLISECONDS_IN_A_SECOND)
    : new Date(session.endedAt);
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
