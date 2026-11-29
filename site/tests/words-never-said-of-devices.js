// SPDX-License-Identifier: AGPL-3.0-only
import { sharedWordingFixture } from "./shared-fixtures.js";

const WORDS_NEVER_SAID_OF_DEVICES = Object.freeze(sharedWordingFixture("words-never-said-of-devices.json").wordsNeverSaidOfDevices);

export function wordsNeverSaidOfDevicesIn(text) {
  const said = text.toLowerCase();
  return WORDS_NEVER_SAID_OF_DEVICES.filter((word) => said.includes(word));
}
