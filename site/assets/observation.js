// SPDX-License-Identifier: AGPL-3.0-only
const OBSERVED_AT_EVERY_LEVEL = [
  "Which apps are running and in use",
  "Windows that hide from screen sharing",
  "Which apps use the microphone",
  "Which camera and microphone devices are in use, and who provides them",
  "How much you type and click, as counts",
];

const WHAT_IS_OBSERVED_AT_EACH_LEVEL = {
  standard: OBSERVED_AT_EVERY_LEVEL,
  full: [...OBSERVED_AT_EVERY_LEVEL, "Which services apps contact, once you approve it with your password"],
};

export const OBSERVATION_LEVELS = Object.keys(WHAT_IS_OBSERVED_AT_EACH_LEVEL);

export const WHAT_IS_NEVER_READ = [
  "Your screen, or anything in a window",
  "What you type or say",
  "Your camera's picture or your microphone's sound",
  "Window titles or web addresses",
  "Anything outside the session",
];

export function whatIsObserved(level) {
  return WHAT_IS_OBSERVED_AT_EACH_LEVEL[level];
}
