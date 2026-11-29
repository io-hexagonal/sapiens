// SPDX-License-Identifier: AGPL-3.0-only
export const WORDS_NEVER_SAID_OF_DEVICES = Object.freeze(["deepfake", "fake", "detected", "virtual", "not hardware", "suspicious", "its microphone"]);

export function wordsNeverSaidOfDevicesIn(text) {
  const said = text.toLowerCase();
  return WORDS_NEVER_SAID_OF_DEVICES.filter((word) => said.includes(word));
}
