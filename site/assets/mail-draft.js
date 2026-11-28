// SPDX-License-Identifier: AGPL-3.0-only
const LINE_ENDING_OF_MAIL = "\r\n";
const ANY_LINE_ENDING = /\r\n|\r|\n/g;

export function mailDraftLink({ title, wording, link }) {
  const subject = `Sapiens for "${title}"`;
  const body = wordingFollowedByTheLink(wording, link).replaceAll(ANY_LINE_ENDING, LINE_ENDING_OF_MAIL);
  return `mailto:?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
}

function wordingFollowedByTheLink(wording, link) {
  const wordingWithoutSpaceAtItsEnd = wording.trimEnd();
  if (wordingWithoutSpaceAtItsEnd === "") {
    return link;
  }
  return wordingWithoutSpaceAtItsEnd.includes(link) ? wordingWithoutSpaceAtItsEnd : `${wordingWithoutSpaceAtItsEnd}\n\n${link}`;
}
