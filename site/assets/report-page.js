// SPDX-License-Identifier: AGPL-3.0-only
import { fillSlots, hide, listItems, show } from "./dom.js";
import { carriesFiles, dropZoneInWords, fileReadInWords, READ_FROM_THE_ADDRESS } from "./file-drop.js";
import { KEY_KEPT_IN_PLACE_OF_ANOTHER, KEY_NOT_KEPT_IN_PLACE_OF_ANOTHER, NOT_A_READING_KEY, keyGivenInWords } from "./kept-key-wording.js";
import { KEEPING, keepKey, keepKeyInPlaceOfTheOneKept, keptKeyOf } from "./kept-keys.js";
import { keptKeyInText } from "./reading-key.js";
import { keptKeyInFile } from "./reading-key-file.js";
import { readReportBytes } from "./report-bytes.js";
import { offerAsksFor, startAsks } from "./report-asks.js";
import { carriesAReport, reportBytesInFragment } from "./report-fragment.js";
import { REFUSAL_OF_A_FILE_NOT_OPENED, asksForTheReadingKey, reportRefusalInWords } from "./report-refusal.js";
import { showReport } from "./report-view.js";
import { titleOfReport } from "./report-summary.js";

const TITLE_OF_CHOOSER = document.title;

const chooser = document.getElementById("chooser");
const dropArea = document.getElementById("drop");
const fileInput = document.getElementById("report-file");
const dropPrompt = document.getElementById("drop-prompt");
const dropAlternative = document.getElementById("drop-alternative");
const dropChoose = document.getElementById("drop-choose");
const fileRead = document.getElementById("file-read");
const keyGiven = document.getElementById("key-given");
const keepInPlace = document.getElementById("keep-in-place");
const refusalNotice = document.getElementById("refusal");
const refusalProblems = document.getElementById("refusal-problems");
const refusalProblemsNote = document.getElementById("refusal-problems-note");
const readingKeyForm = document.getElementById("reading-key-form");
const readingKeyField = document.getElementById("reading-key");
const readingKeyFileInput = document.getElementById("reading-key-file");
const readingKeyProblem = document.getElementById("reading-key-problem");
const reportPage = document.getElementById("report");

let elementsAFileIsHeldOver = 0;
let refusedFileName = null;
let keysGivenOnThisVisit = [];
let sealedReportWaitingForItsKey = null;

startAsks();
showDropZone();
readWhatTheAddressCarries();

window.addEventListener("hashchange", readWhatTheAddressCarries);
fileInput.addEventListener("change", () => readChosenFile(fileInput.files[0]));
readingKeyFileInput.addEventListener("change", () => readChosenFile(readingKeyFileInput.files[0]));

document.addEventListener("dragenter", (event) => {
  if (carriesFiles(event.dataTransfer.types)) {
    elementsAFileIsHeldOver += 1;
    showDropZone();
  }
});
document.addEventListener("dragover", (event) => {
  if (carriesFiles(event.dataTransfer.types)) {
    event.preventDefault();
  }
});
document.addEventListener("dragleave", (event) => {
  if (carriesFiles(event.dataTransfer.types)) {
    elementsAFileIsHeldOver -= 1;
    showDropZone();
  }
});
document.addEventListener("drop", (event) => {
  if (carriesFiles(event.dataTransfer.types)) {
    event.preventDefault();
    elementsAFileIsHeldOver = 0;
    showDropZone();
    readChosenFile(event.dataTransfer.files[0]);
  }
});
readingKeyForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const key = keptKeyInText(readingKeyField.value);
  if (key === null) {
    readingKeyProblem.textContent = NOT_A_READING_KEY;
    show(readingKeyProblem);
    readingKeyField.setAttribute("aria-invalid", "true");
    readingKeyField.focus();
    return;
  }
  takeKey(key);
});
document.getElementById("keep-in-place-of-the-one-kept").addEventListener("click", () => {
  const isKept = keepKeyInPlaceOfTheOneKept(keysGivenOnThisVisit.at(-1)) === KEEPING.kept;
  fillSlots(keyGiven, { "key-given": isKept ? KEY_KEPT_IN_PLACE_OF_ANOTHER : KEY_NOT_KEPT_IN_PLACE_OF_ANOTHER });
  hide(keepInPlace);
});
document.getElementById("read-another").addEventListener("click", () => {
  hide(reportPage);
  hide(refusalNotice);
  hide(keyGiven);
  fileInput.value = "";
  refusedFileName = null;
  sealedReportWaitingForItsKey = null;
  showDropZone();
  show(chooser);
  document.title = TITLE_OF_CHOOSER;
  fileInput.focus();
  window.scrollTo(0, 0);
});

function readWhatTheAddressCarries() {
  const fragment = location.hash;
  if (carriesAReport(fragment)) {
    history.replaceState(null, "", location.pathname + location.search);
    readBytes(reportBytesInFragment(fragment), { nameShownWhenRefused: null, whereItWasRead: READ_FROM_THE_ADDRESS });
  }
}

function takeKey(key) {
  keysGivenOnThisVisit = [...keysGivenOnThisVisit.filter((given) => given !== key), key];
  const keeping = keepKey(key);
  fillSlots(keyGiven, { "key-given": keyGivenInWords(keeping) });
  keepInPlace.hidden = keeping !== KEEPING.anotherKeyIsKept;
  show(keyGiven);
  if (sealedReportWaitingForItsKey === null) {
    hide(refusalNotice);
    refusedFileName = null;
    showDropZone();
  } else {
    readBytes(sealedReportWaitingForItsKey.bytes, sealedReportWaitingForItsKey.source);
  }
}

function keptKeysHeldFor(invitationId) {
  const keptInThisBrowser = keptKeyOf(invitationId);
  return keptInThisBrowser === null ? keysGivenOnThisVisit : [keptInThisBrowser, ...keysGivenOnThisVisit];
}

async function readChosenFile(file) {
  if (file === undefined) {
    return;
  }
  const source = { nameShownWhenRefused: file.name, whereItWasRead: fileReadInWords(file.name) };
  const bytes = await bytesOfFile(file);
  if (bytes === undefined) {
    showRefusal({ refusal: REFUSAL_OF_A_FILE_NOT_OPENED, isSealed: false }, source);
    return;
  }
  const key = keptKeyInFile(bytes);
  if (key === null) {
    readBytes(bytes, source);
  } else {
    takeKey(key);
  }
}

async function readBytes(bytes, source) {
  const reading = await readReportBytes(bytes, keptKeysHeldFor);
  if (reading.report === null) {
    sealedReportWaitingForItsKey = asksForTheReadingKey(reading.refusal, reading.isSealed) ? { bytes, source } : null;
    showRefusal(reading, source);
    return;
  }
  sealedReportWaitingForItsKey = null;
  fileRead.textContent = source.whereItWasRead;
  hide(chooser);
  hide(refusalNotice);
  hide(keyGiven);
  const { findingSections } = showReport(reading.report, { isSealed: reading.isSealed, isOpenedWithAnotherKeyThanTheOneKept: isNotTheKeyKeptHere(reading) });
  offerAsksFor(reading.report, findingSections);
  document.title = `${titleOfReport(reading.report)}. Sapiens`;
  reportPage.querySelector("h1").focus({ preventScroll: true });
  window.scrollTo(0, 0);
}

function isNotTheKeyKeptHere({ report, keptKey }) {
  const keptInThisBrowser = keptKey === null ? null : keptKeyOf(report.invitation.id);
  return keptInThisBrowser !== null && keptInThisBrowser !== keptKey;
}

function showDropZone() {
  const isHeldOver = elementsAFileIsHeldOver > 0;
  const isAReportWaitingForItsKey = sealedReportWaitingForItsKey !== null;
  const words = dropZoneInWords({ isHeldOver, refusedFileName, isAReportWaitingForItsKey });
  dropPrompt.textContent = words.prompt;
  dropAlternative.textContent = words.alternative;
  dropChoose.textContent = words.choose;
  dropArea.classList.toggle("is-over", isHeldOver);
  dropArea.classList.toggle("is-refused", !isHeldOver && refusedFileName !== null && !isAReportWaitingForItsKey);
}

async function bytesOfFile(file) {
  try {
    return new Uint8Array(await file.arrayBuffer());
  } catch {
    return undefined;
  }
}

function showRefusal({ refusal, isSealed }, { nameShownWhenRefused }) {
  const words = reportRefusalInWords(refusal, isSealed);
  refusedFileName = nameShownWhenRefused;
  showDropZone();
  fillSlots(refusalNotice, {
    "what-is-wrong": words.whatIsWrong,
    "what-to-do": words.whatToDo,
    "what-if-nothing-helps": words.whatIfNothingHelps ?? "",
  });
  refusalProblems.replaceChildren(...listItems(refusal.problems));
  refusalProblems.hidden = refusal.problems.length === 0;
  refusalProblemsNote.hidden = refusalProblems.hidden;
  readingKeyForm.hidden = !asksForTheReadingKey(refusal, isSealed);
  readingKeyField.value = "";
  readingKeyFileInput.value = "";
  readingKeyField.removeAttribute("aria-invalid");
  hide(readingKeyProblem);
  hide(reportPage);
  show(chooser);
  show(refusalNotice);
}
