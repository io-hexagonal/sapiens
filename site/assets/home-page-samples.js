// SPDX-License-Identifier: AGPL-3.0-only
export const SAMPLE_ON_THE_PAGE = Object.freeze({ title: "Senior engineer interview", company: "Northwind", appName: "Helper" });

export const SAMPLES = Object.freeze([
  SAMPLE_ON_THE_PAGE,
  Object.freeze({
    title: "Professional certification exam",
    company: "Certa",
    colourOfItsLogo: "#1f4d3a",
    appName: "Answer Panel",
    covered: "09:00 to 10:00 (UTC). 59m 58s observed. It ended on schedule.",
    use: "Background activity for 51m 20s",
    finding: Object.freeze({ level: "hiddenAssistant", label: "Likely hidden AI assistant" }),
    evidence: Object.freeze([
      Object.freeze({ seen: "Contacted listed AI services", services: Object.freeze(["Anthropic", "OpenAI", "Perplexity"]) }),
      Object.freeze({ seen: "Had windows that screen capture cannot see", measure: "51m 20s" }),
      Object.freeze({ seen: "Opened connections to listed AI services", measure: "37" }),
      Object.freeze({ seen: "Ran from outside the usual app folders" }),
    ]),
    appsWithNothingFound: Object.freeze([
      Object.freeze({ name: "Exam Browser", use: "In active use for 58m 12s" }),
      Object.freeze({ name: "Calculator", use: "In active use for 3m 05s" }),
      Object.freeze({ name: "Notes", use: "Idle" }),
    ]),
  }),
  Object.freeze({
    title: "Account opening call",
    company: "Meridian Bank",
    colourOfItsLogo: "#5a2333",
    appName: "Video Call",
    covered: "14:30 to 14:56 (UTC). 26m 02s observed. It ended on schedule.",
    cameraAndMicrophone: Object.freeze({
      said: "No picture and no sound was read.",
      lines: Object.freeze([
        Object.freeze({
          of: "Cameras on this computer",
          seen: "A software camera was on, made by OBS Project",
          measure: "24m 31s",
        }),
        Object.freeze({
          of: "Cameras on this computer",
          seen: "The built-in camera and a software camera were on at the same time",
          measure: "24m 31s",
        }),
        Object.freeze({
          of: "Microphone of Video Call",
          seen: "Took its sound from a software microphone, made by Existential Audio Inc.",
          measure: "26m 02s",
        }),
      ]),
      toWeighItBy: "Noise removal, presenter tools and a phone used as a webcam are software devices too.",
    }),
    appsWithNothingFound: Object.freeze([
      Object.freeze({ name: "Video Call", use: "In passive use for 26m 02s" }),
      Object.freeze({ name: "OBS", use: "Background activity for 26m 02s" }),
      Object.freeze({ name: "Browser", use: "In active use for 21m 44s" }),
    ]),
  }),
]);

export function saidOfSample(wordsOnThePage, sample) {
  return wordsOnThePage.replaceAll(SAMPLE_ON_THE_PAGE.company, sample.company).replaceAll(SAMPLE_ON_THE_PAGE.appName, sample.appName);
}
