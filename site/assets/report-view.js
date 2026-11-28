// SPDX-License-Identifier: AGPL-3.0-only
import { copyOfTemplate, fillSlots } from "./dom.js";
import { clockTime, timeZoneName } from "./local-time.js";
import { readingHelp } from "./reading-help.js";
import {
  appsWithAFinding,
  appsWithoutAFinding,
  durationInWords,
  focusLanes,
  hasNoFindings,
  offsetFromStart,
  summaryOfReport,
  titleOfReport,
  useInWords,
} from "./report-summary.js";

const PILL_STYLE_OF_LEVEL = { aiUse: "use", suspected: "look", hiddenAssistant: "likely" };
const HOW_THE_SESSION_ENDED = { schedule: "It ended on schedule.", candidate: "The candidate ended it." };

export function showReport(report) {
  const page = document.getElementById("report");
  const findings = appsWithAFinding(report);
  const lanes = focusLanes(report);
  const quietApps = appsWithoutAFinding(report);

  fillSlots(page, { title: titleOfReport(report), summary: summaryOfReport(report) });
  document.getElementById("rehearsal-notice").hidden = !report.session.isRehearsal;
  document.getElementById("observed").replaceChildren(
    coverageRow(report),
    ...report.notCovered.map(notCoveredRow),
    ...findings.map((app) => findingSection(app, report)),
  );
  document.getElementById("apps-with-nothing-found-rows").replaceChildren(...quietApps.map(appWithNothingFoundRow));
  document.getElementById("apps-with-nothing-found").hidden = quietApps.length === 0;
  document.getElementById("focus-lanes").replaceChildren(...lanes.map(focusLaneRow));
  document.getElementById("focus").hidden = lanes.length === 0;
  page.hidden = false;
}

function coverageRow(report) {
  const { startedAt, endedAt, endedBy, secondsCovered } = report.session;
  const start = new Date(startedAt);
  const row = observedRow({
    name: "Covered",
    use: `${clockTime(start)} to ${clockTime(new Date(endedAt))} (${timeZoneName(start)}). ${durationInWords(secondsCovered)} observed. ${HOW_THE_SESSION_ENDED[endedBy]}`,
    pill: "Nothing found",
  });
  if (!hasNoFindings(report)) {
    row.querySelector(".pill").remove();
  }
  return row;
}

function notCoveredRow(blindSpot) {
  const row = observedRow({ name: blindSpot.what, use: blindSpot.detail, pill: "Not covered" });
  row.querySelector(".pill").classList.add("blind");
  return row;
}

function observedRow(textBySlot) {
  const row = copyOfTemplate("observed-row");
  fillSlots(row, textBySlot);
  return row;
}

function findingSection(app, report) {
  const section = copyOfTemplate("finding");
  const help = readingHelp({
    appName: app.name,
    finding: app.finding,
    policy: report.invitation === null ? null : report.invitation.policy,
    isRehearsal: report.session.isRehearsal,
  });
  fillSlots(section, { name: app.name, use: useInWords(app), pill: app.finding.label, ...help });
  section.querySelector(".pill").classList.add(PILL_STYLE_OF_LEVEL[app.finding.level]);
  section.querySelector(".ledger").replaceChildren(...app.finding.evidence.map(evidenceRow));
  return section;
}

function evidenceRow(evidence) {
  const row = copyOfTemplate("evidence");
  fillSlots(row, { seen: evidence.seen, measure: evidence.measure ?? "" });
  return row;
}

function appWithNothingFoundRow(app) {
  const row = copyOfTemplate("app-with-nothing-found");
  fillSlots(row, { name: app.name, use: useInWords(app) });
  return row;
}

function focusLaneRow(lane) {
  const row = copyOfTemplate("focus-lane");
  const track = row.querySelector(".track");
  fillSlots(row, { app: lane.app, time: durationInWords(lane.secondsInFocus) });
  track.setAttribute("aria-label", stretchesInWords(lane));
  track.replaceChildren(...lane.stretches.map(stretchMark));
  return row;
}

function stretchMark(stretch) {
  const mark = document.createElement("i");
  mark.style.left = `${stretch.startShare * 100}%`;
  mark.style.width = `${stretch.widthShare * 100}%`;
  return mark;
}

function stretchesInWords(lane) {
  const stretches = lane.stretches.map((stretch) => `${offsetFromStart(stretch.fromSecond)} to ${offsetFromStart(stretch.toSecond)}`);
  return `${lane.app} was in front from ${stretches.join(", and from ")}.`;
}
