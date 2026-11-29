// SPDX-License-Identifier: AGPL-3.0-only
export const SAMPLE_ON_THE_PAGE = Object.freeze({ title: "Senior engineer interview", company: "Northwind", appName: "Helper" });

export const SAMPLES = Object.freeze([
  SAMPLE_ON_THE_PAGE,
  Object.freeze({ title: "Professional certification exam", company: "Certa", appName: "Answer Panel" }),
  Object.freeze({ title: "Client onboarding call", company: "Meridian Bank", appName: "Voice Relay" }),
]);

export function sampleAfter(sample) {
  return SAMPLES[(SAMPLES.indexOf(sample) + 1) % SAMPLES.length];
}

export function saidOfSample(wordsOnThePage, sample) {
  return wordsOnThePage.replaceAll(SAMPLE_ON_THE_PAGE.company, sample.company).replaceAll(SAMPLE_ON_THE_PAGE.appName, sample.appName);
}
