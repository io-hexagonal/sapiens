// SPDX-License-Identifier: AGPL-3.0-only
import { fillSlots, hide, listItems, show } from "./dom.js";
import { carriesFiles, dropZoneInWords, fileReadInWords, READ_FROM_THE_ADDRESS } from "./file-drop.js";
import { readReport } from "./report.js";
import { carriesAReport, readReportInFragment } from "./report-fragment.js";
import { REFUSAL_OF_A_FILE_NOT_OPENED, reportRefusalInWords } from "./report-refusal.js";
import { showReport } from "./report-view.js";
import { titleOfReport } from "./report-summary.js";

const TITLE_OF_CHOOSER = document.title;

const chooser = document.getElementById("chooser");
const dropArea = document.getElementById("drop");
const fileInput = document.getElementById("report-file");
const dropPrompt = document.getElementById("drop-prompt");
const dropAlternative = document.getElementById("drop-alternative");
const fileRead = document.getElementById("file-read");
const refusalNotice = document.getElementById("refusal");
const refusalProblems = document.getElementById("refusal-problems");
const refusalProblemsNote = document.getElementById("refusal-problems-note");
const reportPage = document.getElementById("report");

let elementsAFileIsHeldOver = 0;
let refusedFileName = null;

showDropZone();
readReportInTheAddress();

window.addEventListener("hashchange", readReportInTheAddress);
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
document.getElementById("read-another").addEventListener("click", () => {
  hide(reportPage);
  hide(refusalNotice);
  fileInput.value = "";
  refusedFileName = null;
  showDropZone();
  show(chooser);
  document.title = TITLE_OF_CHOOSER;
  fileInput.focus();
  window.scrollTo(0, 0);
});

function readReportInTheAddress() {
  const fragment = location.hash;
  if (!carriesAReport(fragment)) {
    return;
  }
  history.replaceState(null, "", location.pathname + location.search);
  showReading(readReportInFragment(fragment), { nameShownWhenRefused: null, whereItWasRead: READ_FROM_THE_ADDRESS });
}

async function readChosenFile(file) {
  if (file === undefined) {
    return;
  }
  showReading(await reportInFile(file), { nameShownWhenRefused: file.name, whereItWasRead: fileReadInWords(file.name) });
}

function showReading({ report, refusal }, { nameShownWhenRefused, whereItWasRead }) {
  if (report === null) {
    refusedFileName = nameShownWhenRefused;
    showDropZone();
    showRefusal(refusal);
    return;
  }
  fileRead.textContent = whereItWasRead;
  hide(chooser);
  hide(refusalNotice);
  showReport(report);
  document.title = `${titleOfReport(report)}. Sapiens`;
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

async function reportInFile(file) {
  try {
    return readReport(await file.text());
  } catch {
    return { report: null, refusal: REFUSAL_OF_A_FILE_NOT_OPENED };
  }
}

function showRefusal(refusal) {
  const words = reportRefusalInWords(refusal);
  fillSlots(refusalNotice, { "what-is-wrong": words.whatIsWrong, "what-to-do": words.whatToDo });
  refusalProblems.replaceChildren(...listItems(refusal.problems));
  refusalProblems.hidden = refusal.problems.length === 0;
  refusalProblemsNote.hidden = refusalProblems.hidden;
  hide(reportPage);
  show(chooser);
  show(refusalNotice);
}
