// SPDX-License-Identifier: AGPL-3.0-only
const SEND_IT_AGAIN = "Ask the candidate to send the report file again, exactly as Sapiens saved it.";
const RELOAD_THIS_PAGE = "Reload this page to get its newest copy and try again. If it still does not open, ask the candidate which version of Sapiens made the file.";

const REFUSAL_IN_WORDS = {
  fileNotOpened: {
    whatIsWrong: "This file could not be opened.",
    whatToDo: "Nothing in it is shown. Choose the report file itself, not a folder, and check that it is still where it was.",
  },
  browserCannotRead: {
    whatIsWrong: "This browser cannot open reports.",
    whatToDo: "Nothing in the file is shown. Open this page in a current browser, at an address that starts with https, and choose the file again.",
  },
  unreadable: {
    whatIsWrong: "This is not a Sapiens report.",
    whatToDo: `It could not be read. The report is the file whose name ends in .sapiens. ${SEND_IT_AGAIN}`,
  },
  unknownVersion: {
    whatIsWrong: "This report was written for a different version of Sapiens from the one this page understands.",
    whatToDo: `Nothing in it is shown. ${RELOAD_THIS_PAGE}`,
  },
  invalid: {
    whatIsWrong: "This file does not follow the report format, so it was refused.",
    whatToDo:
      "Nothing in it is shown. A report made by an earlier Sapiens is not sealed and cannot be read here, and sending it again changes nothing: the candidate needs the current app and a new session. Otherwise, ask the candidate to send the report file again, exactly as Sapiens saved it.",
  },
};

const REFUSAL_OF_A_SEALED_REPORT_IN_WORDS = {
  unknownVersion: {
    whatIsWrong: "This report was sealed by a version of Sapiens this page does not know.",
    whatToDo: `Nothing in it is shown. ${RELOAD_THIS_PAGE}`,
  },
  noKey: {
    whatIsWrong: "This browser cannot open this report. It does not have the reading key for this invitation.",
    whatToDo: "Open the report in the browser you made the invitation in, or give this browser the reading key you saved then.",
    whatIfNothingHelps: "If you have neither, this report cannot be opened by anyone. Make a new invitation and ask for a new session.",
  },
  otherInvitation: {
    whatIsWrong: "This report belongs to another invitation than the reading key you gave.",
    whatToDo: "Nothing in it is shown. Give the reading key of the invitation this report came from.",
  },
  changed: {
    whatIsWrong: "This report did not open.",
    whatToDo: `It is not as Sapiens sealed it for this invitation, so nothing in it is shown. Either the file was changed after it was saved, or it was not made for this invitation. ${SEND_IT_AGAIN} If you saved another reading key for this invitation, give it here.`,
  },
  invitationChanged: {
    whatIsWrong: "The invitation in this report is not the one you made.",
    whatToDo:
      "Nothing in it is shown. The session ran under an invitation that differs from yours: its policy, its level, its times or another part was changed after you made it. Ask the candidate to open the invitation link exactly as you sent it and to run the session again.",
  },
  invalid: {
    whatIsWrong: "This report opened unchanged, and what is inside is not a report this page can read.",
    whatToDo: `Nothing in it is shown. ${RELOAD_THIS_PAGE}`,
  },
};

const REFUSALS_ANOTHER_READING_KEY_COULD_ANSWER = ["noKey", "otherInvitation", "changed"];

export const REFUSAL_OF_A_FILE_NOT_OPENED = { reason: "fileNotOpened", problems: [] };

export function reportRefusalInWords(refusal, isSealed = false) {
  return { whatIfNothingHelps: null, ...(isSealed ? REFUSAL_OF_A_SEALED_REPORT_IN_WORDS : REFUSAL_IN_WORDS)[refusal.reason] };
}

export function asksForTheReadingKey(refusal, isSealed) {
  return isSealed && REFUSALS_ANOTHER_READING_KEY_COULD_ANSWER.includes(refusal.reason);
}
