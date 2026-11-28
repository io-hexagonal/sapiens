// SPDX-License-Identifier: AGPL-3.0-only
const OBSERVED_AT_EVERY_LEVEL = [
  "Which apps are running and in use",
  "Windows that hide from screen sharing",
  "Which apps use the microphone",
  "How much you type and click, as counts",
];

const ALSO_OBSERVED_AT_THE_FULL_LEVEL = ["Which services apps contact, once you approve it with your password"];

export const WHAT_IS_NEVER_READ = [
  "Your screen, or anything in a window",
  "What you type or say",
  "Window titles or web addresses",
  "Anything outside the session",
];

export function whatIsObserved(level) {
  return level === "full" ? [...OBSERVED_AT_EVERY_LEVEL, ...ALSO_OBSERVED_AT_THE_FULL_LEVEL] : OBSERVED_AT_EVERY_LEVEL;
}
