// SPDX-License-Identifier: AGPL-3.0-only
const ONLY_THIS_OPENS_THE_REPORT = "Only this key opens the report.";
const WHERE_TO_SAVE_IT = "Save it where only you can reach it, and send it to nobody.";

const KEY_GIVEN_IN_WORDS = {
  kept: "This browser now keeps the reading key you gave, and sends it nowhere.",
  refused: "This browser could not keep the reading key. It is held until this page is closed, so open the report now, and keep your reading key file.",
  anotherKeyIsKept: "This browser keeps a different reading key for that invitation. The one you just gave is used on this page as well.",
};

export const NOT_A_READING_KEY = "That is not a whole reading key. Copy the line again from the file you saved, or choose the file itself.";
export const KEY_KEPT_IN_PLACE_OF_ANOTHER = "This browser now keeps the reading key you gave, in place of the one it kept before.";
export const KEY_NOT_KEPT_IN_PLACE_OF_ANOTHER = "This browser could not keep the reading key you gave. It is still used on this page.";

export function whereTheKeyIsKeptInWords(isKeptInThisBrowser) {
  return isKeptInThisBrowser
    ? `${ONLY_THIS_OPENS_THE_REPORT} This browser keeps it, so the report opens here. If this browser's data is cleared and you have not saved the key, nobody can read the report. ${WHERE_TO_SAVE_IT}`
    : `${ONLY_THIS_OPENS_THE_REPORT} This browser could not keep it, so the copy you save now is the only thing that opens the report. ${WHERE_TO_SAVE_IT}`;
}

export function whetherTheKeyIsSavedInWords({ isSaved, isKeptInThisBrowser }) {
  if (isSaved) {
    return "Saved. Keep it where only you can reach it.";
  }
  return isKeptInThisBrowser
    ? "Not saved yet. Closing this loses the only copy outside this browser."
    : "Not saved yet. Closing this loses the only copy there is.";
}

export function keyGivenInWords(keeping) {
  return KEY_GIVEN_IN_WORDS[keeping];
}
