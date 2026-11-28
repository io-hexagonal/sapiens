// SPDX-License-Identifier: AGPL-3.0-only
import { fillSlots, hide, listItems, show } from "./dom.js";
import { carriesFiles, dropZoneInWords, fileReadInWords } from "./file-drop.js";
import { readReport } from "./report.js";
import { showReport } from "./report-view.js";
import { titleOfReport } from "./report-summary.js";

const TITLE_OF_CHOOSER = document.title;

const SEND_IT_AGAIN = "Ask the candidate to send the report file again, exactly as Sapiens saved it.";

const REFUSAL_IN_WORDS = {
  couldNotBeRead: {
    whatIsWrong: "This file could not be opened.",
    whatToDo: "Nothing in it is shown. Choose the report file itself, not a folder, and check that it is still where it was.",
  },
  notJson: { whatIsWrong: "This file is not a Sapiens report.", whatToDo: `It could not be read. ${SEND_IT_AGAIN}` },
  unknownVersion: {
    whatIsWrong: "This report was written for a different version of Sapiens from the one this page understands.",
    whatToDo:
      "Nothing in it is shown. Reload this page to get its newest copy and try again. If it still does not open, ask the candidate which version of Sapiens made the file.",
  },
  invalid: {
    whatIsWrong: "This file does not follow the report format, so it was refused.",
    whatToDo: `Nothing in it is shown. ${SEND_IT_AGAIN}`,
  },
};

const chooser = document.getElementById("chooser");
const dropArea = document.getElementById("drop");
const fileInput = document.getElementById("report-file");
const dropInvitation = document.getElementById("drop-invitation");
const dropAlternative = document.getElementById("drop-alternative");
const fileRead = document.getElementById("file-read");
const refusalNotice = document.getElementById("refusal");
const refusalProblems = document.getElementById("refusal-problems");
const refusalProblemsNote = document.getElementById("refusal-problems-note");
const reportPage = document.getElementById("report");

let elementsAFileIsHeldOver = 0;
let refusedFileName = null;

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

async function readChosenFile(file) {
  if (file === undefined) {
    return;
  }
  const { report, refusal } = await reportInFile(file);
  if (report === null) {
    refusedFileName = file.name;
    showDropZone();
    showRefusal(refusal);
    return;
  }
  fileRead.textContent = fileReadInWords(file.name);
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
  dropInvitation.textContent = words.invitation;
  dropAlternative.textContent = words.alternative;
  dropArea.classList.toggle("is-over", isHeldOver);
  dropArea.classList.toggle("is-refused", !isHeldOver && refusedFileName !== null);
}

async function reportInFile(file) {
  try {
    return readReport(await file.text());
  } catch {
    return { report: null, refusal: { reason: "couldNotBeRead", problems: [] } };
  }
}

function showRefusal(refusal) {
  const words = REFUSAL_IN_WORDS[refusal.reason];
  fillSlots(refusalNotice, { "what-is-wrong": words.whatIsWrong, "what-to-do": words.whatToDo });
  refusalProblems.replaceChildren(...listItems(refusal.problems));
  refusalProblems.hidden = refusal.problems.length === 0;
  refusalProblemsNote.hidden = refusalProblems.hidden;
  hide(reportPage);
  show(chooser);
  show(refusalNotice);
}
