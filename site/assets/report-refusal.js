// SPDX-License-Identifier: AGPL-3.0-only
const SEND_IT_AGAIN = "Ask the candidate to send the report file again, exactly as Sapiens saved it.";

const REFUSAL_IN_WORDS = {
  fileNotOpened: {
    whatIsWrong: "This file could not be opened.",
    whatToDo: "Nothing in it is shown. Choose the report file itself, not a folder, and check that it is still where it was.",
  },
  unreadable: { whatIsWrong: "This file is not a Sapiens report.", whatToDo: `It could not be read. ${SEND_IT_AGAIN}` },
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

export const REFUSAL_OF_A_FILE_NOT_OPENED = { reason: "fileNotOpened", problems: [] };

export function reportRefusalInWords(refusal) {
  return REFUSAL_IN_WORDS[refusal.reason];
}
