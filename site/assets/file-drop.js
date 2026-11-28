// SPDX-License-Identifier: AGPL-3.0-only
const KIND_OF_DRAG_THAT_CARRIES_FILES = "Files";

const WORDS_WHILE_WAITING = {
  invitation: "Drop the report file here",
  alternative: "Its name ends in .sapiens.json. You can also choose it from your files.",
};

const WORDS_WHILE_A_FILE_IS_HELD_OVER = {
  invitation: "Let go to read the file",
  alternative: "Its name should end in .sapiens.json.",
};

export function carriesFiles(kindsOfThingsDragged) {
  return Array.from(kindsOfThingsDragged).includes(KIND_OF_DRAG_THAT_CARRIES_FILES);
}

export function dropZoneInWords({ isHeldOver, refusedFileName }) {
  if (isHeldOver) {
    return WORDS_WHILE_A_FILE_IS_HELD_OVER;
  }
  if (refusedFileName === null) {
    return WORDS_WHILE_WAITING;
  }
  return {
    invitation: `${refusedFileName} was not opened`,
    alternative: "Drop another file here, or choose one from your files.",
  };
}

export function fileReadInWords(fileName) {
  return `Read from ${fileName}.`;
}
