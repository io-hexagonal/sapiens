// SPDX-License-Identifier: AGPL-3.0-only
const SEND_IT_AGAIN = "Ask the candidate to send the report file again, exactly as Sapiens saved it.";
const RELOAD_THIS_PAGE = "Reload this page to get its newest copy and try again. If it still does not open, ask the candidate which version of Sapiens made the file.";

const REFUSAL_IN_WORDS = {
  fileNotOpened: {
    whatIsWrong: "This file could not be opened.",
    whatToDo: "Nothing in it is shown. Choose the report file itself, not a folder, and check that it is still where it was.",
  },
  unreadable: {
    whatIsWrong: "This is not a Sapiens report.",
    whatToDo: `It could not be read. If it came as a link, the mail may have cut the link short. ${SEND_IT_AGAIN}`,
  },
  unknownVersion: {
    whatIsWrong: "This report was written for a different version of Sapiens from the one this page understands.",
    whatToDo: `Nothing in it is shown. ${RELOAD_THIS_PAGE}`,
  },
  invalid: {
    whatIsWrong: "This file does not follow the report format, so it was refused.",
    whatToDo: `Nothing in it is shown. ${SEND_IT_AGAIN}`,
  },
};

const REFUSAL_OF_A_SEALED_REPORT_IN_WORDS = {
  unknownVersion: {
    whatIsWrong: "This report was sealed by a version of Sapiens this page does not know.",
    whatToDo: `Nothing in it is shown. ${RELOAD_THIS_PAGE}`,
  },
  noKey: {
    whatIsWrong: "This browser holds no reading key for the invitation this report names.",
    whatToDo:
      "Nothing in it is shown. The key is kept by the browser the invitation was made in: open the report there, or give this browser the reading link you saved when you made the invitation.",
  },
  otherInvitation: {
    whatIsWrong: "This report and the reading key belong to different invitations.",
    whatToDo:
      "Nothing in it is shown. Give the reading link of the invitation this report came from. If that is the one you gave, the report was sealed under another invitation than the one it reports on, and it stays closed.",
  },
  changed: {
    whatIsWrong: "This report did not open.",
    whatToDo: `Either it was changed after Sapiens sealed it, or it was sealed to another key than the one held for this invitation. The two cannot be told apart, and nothing in it is shown. If it came as a link, the mail may have cut the link short. ${SEND_IT_AGAIN}`,
  },
  invalid: {
    whatIsWrong: "This report opened unchanged, and what is inside is not a report this page can read.",
    whatToDo: `Nothing in it is shown. ${RELOAD_THIS_PAGE}`,
  },
};

const REFUSALS_ANOTHER_READING_KEY_COULD_ANSWER = ["noKey", "otherInvitation"];

export const REFUSAL_OF_A_FILE_NOT_OPENED = { reason: "fileNotOpened", problems: [] };

export function reportRefusalInWords(refusal, isSealed = false) {
  return (isSealed ? REFUSAL_OF_A_SEALED_REPORT_IN_WORDS : REFUSAL_IN_WORDS)[refusal.reason];
}

export function asksForTheReadingLink(refusal, isSealed) {
  return isSealed && REFUSALS_ANOTHER_READING_KEY_COULD_ANSWER.includes(refusal.reason);
}
