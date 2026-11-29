// SPDX-License-Identifier: AGPL-3.0-only
import { fillSlots, hide, listItems, show } from "./dom.js";
import { carriesFiles, dropZoneInWords, fileReadInWords, READ_FROM_THE_ADDRESS } from "./file-drop.js";
import { NOT_A_READING_LINK, keyTakenFromAReadingLinkInWords } from "./kept-key-wording.js";
import { keepKey, keptKeyOf } from "./kept-keys.js";
import { keptKeyInReadingLink } from "./reading-key.js";
import { readReportBytes } from "./report-bytes.js";
import { carriesAKeptKey, carriesAReport, keptKeyInFragment, reportBytesInFragment } from "./report-fragment.js";
import { REFUSAL_OF_A_FILE_NOT_OPENED, asksForTheReadingLink, reportRefusalInWords } from "./report-refusal.js";
import { showReport } from "./report-view.js";
import { titleOfReport } from "./report-summary.js";

const TITLE_OF_CHOOSER = document.title;

const chooser = document.getElementById("chooser");
const dropArea = document.getElementById("drop");
const fileInput = document.getElementById("report-file");
const dropPrompt = document.getElementById("drop-prompt");
const dropAlternative = document.getElementById("drop-alternative");
const fileRead = document.getElementById("file-read");
const keyTaken = document.getElementById("key-taken");
const refusalNotice = document.getElementById("refusal");
const refusalProblems = document.getElementById("refusal-problems");
const refusalProblemsNote = document.getElementById("refusal-problems-note");
const readingLinkForm = document.getElementById("reading-link-form");
const readingLinkField = document.getElementById("reading-link");
const readingLinkProblem = document.getElementById("reading-link-problem");
const reportPage = document.getElementById("report");

let elementsAFileIsHeldOver = 0;
let refusedFileName = null;
let keyOfferedOnThisVisit = null;
let sealedReportWaitingForItsKey = null;

showDropZone();
readWhatTheAddressCarries();

window.addEventListener("hashchange", readWhatTheAddressCarries);
fileInput.addEventListener("change", () => readChosenFile(fileInput.files[0]));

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
readingLinkForm.addEventListener("submit", (event) => {
  event.preventDefault();
  const key = keptKeyInReadingLink(readingLinkField.value);
  if (key === null) {
    readingLinkProblem.textContent = NOT_A_READING_LINK;
    show(readingLinkProblem);
    readingLinkField.setAttribute("aria-invalid", "true");
    readingLinkField.focus();
    return;
  }
  takeKey(key);
  readSealedReportThatWaited();
});
document.getElementById("read-another").addEventListener("click", () => {
  hide(reportPage);
  hide(refusalNotice);
  hide(keyTaken);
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
  if (carriesAKeptKey(fragment)) {
    takeItOutOfTheAddress();
    takeKeyInTheAddress(keptKeyInFragment(fragment));
  } else if (carriesAReport(fragment)) {
    takeItOutOfTheAddress();
    readBytes(reportBytesInFragment(fragment), { nameShownWhenRefused: null, whereItWasRead: READ_FROM_THE_ADDRESS });
  }
}

function takeItOutOfTheAddress() {
  history.replaceState(null, "", location.pathname + location.search);
}

function takeKeyInTheAddress(key) {
  const isKeptInThisBrowser = key !== null && takeKey(key);
  keyTaken.textContent = keyTakenFromAReadingLinkInWords({ isWhole: key !== null, isKeptInThisBrowser });
  show(keyTaken);
  readSealedReportThatWaited();
}

function takeKey(key) {
  keyOfferedOnThisVisit = key;
  return keepKey(key);
}

function keptKeyHeldFor(invitationId) {
  return keptKeyOf(invitationId) ?? keyOfferedOnThisVisit;
}

function readSealedReportThatWaited() {
  if (sealedReportWaitingForItsKey !== null) {
    readBytes(sealedReportWaitingForItsKey.bytes, sealedReportWaitingForItsKey.source);
  }
}

async function readChosenFile(file) {
  if (file === undefined) {
    return;
  }
  const source = { nameShownWhenRefused: file.name, whereItWasRead: fileReadInWords(file.name) };
  const bytes = await bytesOfFile(file);
  if (bytes === undefined) {
    showRefusal({ refusal: REFUSAL_OF_A_FILE_NOT_OPENED, isSealed: false }, source);
  } else {
    readBytes(bytes, source);
  }
}

async function readBytes(bytes, source) {
  const reading = await readReportBytes(bytes, keptKeyHeldFor);
  if (reading.report === null) {
    sealedReportWaitingForItsKey = asksForTheReadingLink(reading.refusal, reading.isSealed) ? { bytes, source } : null;
    showRefusal(reading, source);
    return;
  }
  sealedReportWaitingForItsKey = null;
  fileRead.textContent = source.whereItWasRead;
  hide(chooser);
  hide(refusalNotice);
  hide(keyTaken);
  showReport(reading.report, reading.isSealed);
  document.title = `${titleOfReport(reading.report)}. Sapiens`;
  reportPage.querySelector("h1").focus({ preventScroll: true });
  window.scrollTo(0, 0);
}

function showDropZone() {
  const isHeldOver = elementsAFileIsHeldOver > 0;
  const words = dropZoneInWords({ isHeldOver, refusedFileName });
  dropPrompt.textContent = words.prompt;
  dropAlternative.textContent = words.alternative;
  dropArea.classList.toggle("is-over", isHeldOver);
  dropArea.classList.toggle("is-refused", !isHeldOver && refusedFileName !== null);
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
  fillSlots(refusalNotice, { "what-is-wrong": words.whatIsWrong, "what-to-do": words.whatToDo });
  refusalProblems.replaceChildren(...listItems(refusal.problems));
  refusalProblems.hidden = refusal.problems.length === 0;
  refusalProblemsNote.hidden = refusalProblems.hidden;
  readingLinkForm.hidden = !asksForTheReadingLink(refusal, isSealed);
  readingLinkField.value = "";
  readingLinkField.removeAttribute("aria-invalid");
  hide(readingLinkProblem);
  hide(reportPage);
  show(chooser);
  show(refusalNotice);
}
