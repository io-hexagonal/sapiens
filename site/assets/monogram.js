// SPDX-License-Identifier: AGPL-3.0-only
const LETTER_OR_DIGIT = /\p{L}|\p{N}/u;
const NO_LETTER_OR_DIGIT = "?";

export function monogramOf(name) {
  const firstLetter = Array.from(name.trim()).find((character) => LETTER_OR_DIGIT.test(character));
  return firstLetter === undefined ? NO_LETTER_OR_DIGIT : firstLetter.toLocaleUpperCase("en");
}
