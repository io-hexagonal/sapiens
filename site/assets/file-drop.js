// SPDX-License-Identifier: AGPL-3.0-only
const KIND_OF_DRAG_THAT_CARRIES_FILES = "Files";

const WORDS_WHILE_WAITING = {
  prompt: "Drop the report file here",
  alternative: "Its name ends in .sapiens. You can also choose it from your files.",
  choose: "Choose a report",
};

const WORDS_WHILE_A_FILE_IS_HELD_OVER = {
  prompt: "Let go to read the file",
  alternative: "A report's name ends in .sapiens, or in .sapiens.json for a rehearsal. A reading key is the text file you saved with the invitation.",
  choose: "Choose a file",
};

const WORDS_WHILE_A_REPORT_WAITS_FOR_ITS_KEY = {
  prompt: "Drop your reading key file here",
  alternative: "The report is waiting, and opens as soon as its key is given. You can also drop another report.",
  choose: "Choose a file",
};

export const READ_FROM_THE_ADDRESS = "Read from the link you opened. To read it again, open that link again.";

export function carriesFiles(kindsOfThingsDragged) {
  return Array.from(kindsOfThingsDragged).includes(KIND_OF_DRAG_THAT_CARRIES_FILES);
}

export function dropZoneInWords({ isHeldOver, refusedFileName, isAReportWaitingForItsKey = false }) {
  if (isHeldOver) {
    return WORDS_WHILE_A_FILE_IS_HELD_OVER;
  }
  if (isAReportWaitingForItsKey) {
    return WORDS_WHILE_A_REPORT_WAITS_FOR_ITS_KEY;
  }
  if (refusedFileName === null) {
    return WORDS_WHILE_WAITING;
  }
  return {
    prompt: `${refusedFileName} was not opened`,
    alternative: "Drop another file here, or choose one from your files.",
    choose: WORDS_WHILE_WAITING.choose,
  };
}

export function fileReadInWords(fileName) {
  return `Read from ${fileName}.`;
}
