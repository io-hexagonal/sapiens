// SPDX-License-Identifier: AGPL-3.0-only
const WHAT_THE_READING_KEY_IS = "The report comes back sealed, and only its reading key opens it.";
const WHO_MAY_HAVE_THE_READING_LINK = "Whoever has it can read the report, so send it to nobody.";

export const NOT_A_READING_LINK = "That is not a whole reading link. Copy it again from where you saved it: it has #key= in it.";

export function whereTheKeyIsKeptInWords(isKeptInThisBrowser) {
  return isKeptInThisBrowser
    ? `${WHAT_THE_READING_KEY_IS} This browser now keeps that key and sends it nowhere, so the report opens here. Clearing this browser's data removes the key: save this reading link as a backup, where only you can reach it. ${WHO_MAY_HAVE_THE_READING_LINK}`
    : `${WHAT_THE_READING_KEY_IS} This browser could not keep the key, so this reading link is the only thing that opens the report. Save it now, where only you can reach it. ${WHO_MAY_HAVE_THE_READING_LINK}`;
}

export function keyTakenFromAReadingLinkInWords({ isWhole, isKeptInThisBrowser }) {
  if (!isWhole) {
    return "The reading link this page was opened with is not whole, so it gave no key. Copy it again from where you saved it.";
  }
  return isKeptInThisBrowser
    ? "This browser now keeps the reading key of that invitation, and sends it nowhere. Open its report here."
    : "This browser did not keep the reading key: it refused to store it, or it already keeps another key for that invitation, which it goes on using. The key is held until this page is closed, so open the report now.";
}
