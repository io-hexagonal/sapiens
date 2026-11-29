// SPDX-License-Identifier: AGPL-3.0-only
import { copyOfTemplate, fillSlots, showImageOrHide } from "./dom.js";
import { NO_PICTURE_AND_NO_SOUND_READ, NOT_COVERED, NOTHING_FOUND, PILL_STYLE_OF_LEVEL } from "./evidence-wording.js";
import { listedAiTool, nameAsShown } from "./listed-ai-tools.js";
import { listingOffer, listingRequestLink } from "./listing-request.js";
import { monogramOf } from "./monogram.js";
import { readingHelp, readingHelpOfCameraAndMicrophone } from "./reading-help.js";
import { cameraAndMicrophoneFindingOf } from "./report.js";
import { repositoryAddressOfPagesSite } from "./repository.js";
import {
  appsWithAFinding,
  appsWithoutAFinding,
  cameraAndMicrophoneGroups,
  cameraAndMicrophoneLines,
  coverageInWords,
  durationInWords,
  focusLanes,
  hasNoFindings,
  howTheSessionDiffersFromTheSchedule,
  partsOfTheOperatingSystemLeftOutInWords,
  scheduleInWords,
  sealInWords,
  stretchesInWords,
  summaryOfReport,
  titleOfReport,
  useInWords,
  writtenByInWords,
} from "./report-summary.js";
import { markOfService, servicesInWords } from "./service-marks.js";

let hasAskedForAStar = false;
let isListingOffered = false;

for (const control of document.querySelectorAll("[data-closes-the-asks]")) {
  control.addEventListener("click", () => document.getElementById("asks").close());
}
document.getElementById("star-on-github").addEventListener("click", offerListingAfterAStarOrClose);

export function showReport(report, { isSealed, isOpenedWithAnotherKeyThanTheOneKept }) {
  const page = document.getElementById("report");
  const findings = appsWithAFinding(report);
  const lanes = focusLanes(report);
  const quietApps = appsWithoutAFinding(report);
  const cameraAndMicrophoneFinding = cameraAndMicrophoneFindingOf(report);

  const seal = sealInWords(report, isSealed, isOpenedWithAnotherKeyThanTheOneKept);
  const difference = howTheSessionDiffersFromTheSchedule(report);

  fillSlots(page, {
    title: titleOfReport(report),
    summary: summaryOfReport(report),
    seal: seal.statement,
    "seal-meaning": seal.meaning,
    "written-by": writtenByInWords(report),
    "schedule-difference": difference?.statement ?? "",
    "schedule-difference-meaning": difference?.meaning ?? "",
  });
  document.getElementById("schedule-difference").hidden = difference === null;
  showImageOrHide(document.getElementById("company-logo"), report.invitation?.logo ?? null);
  document.getElementById("rehearsal-notice").hidden = !report.session.isRehearsal;
  offerListing(report);
  document.getElementById("observed").replaceChildren(
    ...scheduleRows(report),
    coverageRow(report),
    ...report.notCovered.map(notCoveredRow),
    ...findings.map((app) => findingSection(app, report)),
    ...(cameraAndMicrophoneFinding === null ? [] : [cameraAndMicrophoneFindingSection(cameraAndMicrophoneFinding, report)]),
  );
  const deviceGroups = cameraAndMicrophoneFinding === null ? cameraAndMicrophoneGroups(report) : [];
  document.getElementById("camera-and-microphone-groups").replaceChildren(...deviceGroups.map(deviceGroup));
  document.getElementById("camera-and-microphone").hidden = deviceGroups.length === 0;
  const leftOut = partsOfTheOperatingSystemLeftOutInWords(report);
  const leftOutNote = document.getElementById("parts-of-the-operating-system-left-out");
  document.getElementById("apps-with-nothing-found-rows").replaceChildren(...quietApps.map(appWithNothingFoundRow));
  leftOutNote.textContent = leftOut ?? "";
  leftOutNote.hidden = leftOut === null;
  document.getElementById("apps-with-nothing-found").hidden = quietApps.length === 0 && leftOut === null;
  document.getElementById("focus-lanes").replaceChildren(...lanes.map(focusLaneRow));
  document.getElementById("focus").hidden = lanes.length === 0;
  page.hidden = false;
}

function askForAStarOnceAFindingIsOpened(finding) {
  const repository = repositoryAddressOfPagesSite(location);
  if (repository === null) {
    return;
  }
  finding.addEventListener("toggle", () => {
    if (finding.open && !hasAskedForAStar) {
      hasAskedForAStar = true;
      document.getElementById("star-on-github").href = repository;
      showInTheAsks("star");
      document.getElementById("asks").showModal();
    }
  });
}

function offerListingAfterAStarOrClose() {
  if (isListingOffered) {
    showInTheAsks("listing-after-a-star");
    document.getElementById("listing-heading").focus();
  } else {
    document.getElementById("asks").close();
  }
}

function showInTheAsks(idOfTheAsk) {
  for (const ask of document.querySelectorAll("#asks > section")) {
    ask.hidden = ask.id !== idOfTheAsk;
  }
}

function offerListing(report) {
  isListingOffered = !report.session.isRehearsal && report.invitation !== null;
  document.getElementById("listing").hidden = !isListingOffered;
  if (!isListingOffered) {
    return;
  }
  const { company, interviewer } = report.invitation;
  for (const words of document.querySelectorAll("[data-listing-offer]")) {
    words.textContent = listingOffer(company);
  }
  for (const link of document.querySelectorAll("[data-asks-to-be-listed]")) {
    link.href = listingRequestLink({ company, interviewer });
  }
}

function scheduleRows(report) {
  if (report.invitation === null) {
    return [];
  }
  const row = observedRow({ name: "Scheduled", use: scheduleInWords(report.invitation), pill: "" });
  row.querySelector(".pill").remove();
  return [row];
}

function coverageRow(report) {
  const row = observedRow({ name: "Covered", use: coverageInWords(report.session), pill: NOTHING_FOUND });
  if (!hasNoFindings(report)) {
    row.querySelector(".pill").remove();
  }
  return row;
}

function notCoveredRow(blindSpot) {
  const row = observedRow({ name: blindSpot.what, use: blindSpot.detail, pill: NOT_COVERED });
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
  const help = readingHelp({ appName: nameAsShown(app.name), finding: app.finding, policy: report.invitation.policy });
  fillSlots(section, { name: nameAsShown(app.name), use: useInWords(app), pill: app.finding.label, ...help });
  section.querySelector(".pill").classList.add(PILL_STYLE_OF_LEVEL[app.finding.level]);
  section.querySelector(".app-icon-place").replaceWith(appIcon(app));
  section.querySelector(".ledger").replaceChildren(...app.finding.evidence.map(evidenceRow));
  askForAStarOnceAFindingIsOpened(section);
  return section;
}

function cameraAndMicrophoneFindingSection(finding, report) {
  const section = copyOfTemplate("camera-and-microphone-finding");
  const { question, worthKnowing } = readingHelpOfCameraAndMicrophone(finding);
  fillSlots(section, { use: NO_PICTURE_AND_NO_SOUND_READ, pill: finding.label, question, "worth-knowing": worthKnowing });
  section.querySelector(".pill").classList.add(PILL_STYLE_OF_LEVEL[finding.level]);
  section.querySelector(".ledger").replaceChildren(...cameraAndMicrophoneLines(report).map(cameraOrMicrophoneEvidenceRow));
  askForAStarOnceAFindingIsOpened(section);
  return section;
}

function cameraOrMicrophoneEvidenceRow(line) {
  const row = copyOfTemplate("camera-or-microphone-evidence");
  fillSlots(row, { of: line.of, seen: line.seen, note: line.note ?? "", measure: line.measure ?? "" });
  return row;
}

function appIcon({ name, icon }) {
  const markOfItsMaker = icon === null ? markOfTheMakerOf(name) : null;
  if (markOfItsMaker !== null) {
    const image = copyOfTemplate("app-icon");
    image.src = new URL(markOfItsMaker, import.meta.url).href;
    image.alt = nameAsShown(name);
    return image;
  }
  if (icon === null) {
    const plainIcon = copyOfTemplate("plain-app-icon");
    plainIcon.setAttribute("aria-label", nameAsShown(name));
    plainIcon.textContent = monogramOf(nameAsShown(name));
    return plainIcon;
  }
  const image = copyOfTemplate("app-icon");
  image.src = icon;
  image.alt = nameAsShown(name);
  return image;
}

function markOfTheMakerOf(nameOfTheApp) {
  const tool = listedAiTool(nameOfTheApp);
  return tool === null ? null : markOfService(tool.service).file;
}

function evidenceRow(evidence) {
  const row = copyOfTemplate("evidence");
  fillSlots(row, { seen: evidence.seen, measure: evidence.measure ?? "" });
  if (evidence.services.length > 0) {
    row.querySelector(".measure").replaceWith(servicesMeasure(evidence.services));
  }
  return row;
}

function servicesMeasure(services) {
  const measure = copyOfTemplate("services");
  measure.setAttribute("aria-label", servicesInWords(services));
  measure.replaceChildren(...services.map((name) => serviceMark(markOfService(name))));
  return measure;
}

function serviceMark({ name, file, monogram }) {
  if (file === null) {
    const plainMark = copyOfTemplate("plain-service-mark");
    plainMark.title = name;
    plainMark.textContent = monogram;
    return plainMark;
  }
  const mark = copyOfTemplate("service-mark");
  mark.src = new URL(file, import.meta.url).href;
  mark.title = name;
  return mark;
}

function deviceGroup({ of, lines }) {
  const group = copyOfTemplate("device-group");
  fillSlots(group, { of });
  group.querySelector(".rows").replaceChildren(...lines.map(deviceLineRow));
  return group;
}

function deviceLineRow(line) {
  const row = copyOfTemplate("device-line");
  fillSlots(row, { seen: line.seen, note: line.note ?? "", measure: line.measure ?? "" });
  return row;
}

function appWithNothingFoundRow(app) {
  const row = copyOfTemplate("app-with-nothing-found");
  fillSlots(row, { name: nameAsShown(app.name), use: useInWords(app) });
  return row;
}

function focusLaneRow(lane) {
  const row = copyOfTemplate("focus-lane");
  const track = row.querySelector(".track");
  fillSlots(row, { app: nameAsShown(lane.app), time: durationInWords(lane.secondsInFocus) });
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
