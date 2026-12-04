// SPDX-License-Identifier: AGPL-3.0-only
import { sharedWordingFixture } from "./shared-fixtures.js";

const WORDS_NEVER_SAID = Object.freeze(sharedWordingFixture("words-never-said.json").wordsNeverSaid);

export function wordsNeverSaidIn(text) {
  const said = text.toLowerCase();
  return WORDS_NEVER_SAID.filter((word) => said.includes(word));
}
