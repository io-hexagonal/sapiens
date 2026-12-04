// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { evidenceLine, lineSaying, textMeasure, writePill } from "../assets/evidence-view.js";
import { markupOf, pageOfElements } from "./page-of-elements.js";
import { sampleFinding } from "./samples.js";

const SITE = new URL("../", import.meta.url);
const HOME_PAGE = readFileSync(new URL("index.html", SITE), "utf8");
const SCRIPTS_OF_THE_PAGES_THAT_SHOW_EVIDENCE = ["assets/home-page.js", "assets/report-view.js"];

globalThis.document = pageOfElements;

function markupOfLine(evidence) {
  return markupOf(evidenceLine(evidence), SITE.href);
}

test("an evidence line that names services shows the mark of each, named for a pointer and said in words for a screen reader", () => {
  assert.equal(
    markupOfLine({ seen: "Contacted listed AI services", measure: null, services: ["OpenAI", "Deepgram"] }),
    '<li><span class="seen">Contacted listed AI services</span><span class="measure services" role="img" aria-label="OpenAI, Deepgram">' +
      '<img class="service-mark" src="assets/service-marks/openai.svg" alt="" title="OpenAI">' +
      '<img class="service-mark" src="assets/service-marks/deepgram.svg" alt="" title="Deepgram"></span></li>',
  );
});

test("a service with no mark is shown by a plain mark of its first letter, named the same way", () => {
  assert.equal(
    markupOfLine({ seen: "Contacted listed speech-to-text services", measure: null, services: ["Rev AI"] }),
    '<li><span class="seen">Contacted listed speech-to-text services</span><span class="measure services" role="img" aria-label="Rev AI">' +
      '<span class="service-mark plain" title="Rev AI">R</span></span></li>',
  );
});

test("an evidence line that names no service shows its measure, or none", () => {
  assert.equal(markupOfLine({ seen: "Used the microphone", measure: "30m 02s", services: [] }), '<li><span class="seen">Used the microphone</span><span class="measure">30m 02s</span></li>');
  assert.equal(markupOfLine({ seen: "Not signed by any developer", measure: null, services: [] }), '<li><span class="seen">Not signed by any developer</span><span class="measure"></span></li>');
  assert.equal(markupOfLine({ seen: "Used the microphone", measure: "30m 02s" }), markupOf(lineSaying("Used the microphone", textMeasure("30m 02s")), SITE.href));
});

test("the sample report written on the home page is built as the lines both pages draw", () => {
  const linesOfTheSample = [
    { seen: "Contacted listed AI services", measure: null, services: ["OpenAI", "Deepgram"] },
    { seen: "Had windows that screen capture cannot see", measure: "28m 10s", services: [] },
    { seen: "Used the microphone", measure: "30m 02s", services: [] },
    { seen: "Not signed by any developer", measure: null, services: [] },
  ];
  for (const line of linesOfTheSample) {
    assert.ok(HOME_PAGE.includes(markupOfLine(line)), line.seen);
  }
});

test("a pill says the label of its finding in the style of its level, whatever it showed before", () => {
  const pill = pageOfElements.createElement("span");
  pill.className = "pill likely";
  writePill(pill, sampleFinding({ level: "aiUse", label: "AI use" }));
  assert.equal(markupOf(pill, SITE.href), '<span class="pill use">AI use</span>');
});

test("the home page and the report page both draw evidence with the one module, and neither builds a mark of its own", () => {
  for (const path of SCRIPTS_OF_THE_PAGES_THAT_SHOW_EVIDENCE) {
    const script = readFileSync(new URL(path, SITE), "utf8");
    assert.match(script, /import \{[^}]*\bevidenceLine\b[^}]*\bwritePill\b[^}]*\} from "\.\/evidence-view\.js";/, path);
    assert.doesNotMatch(script, /"service-mark( plain)?"|measure services|PILL_STYLE_OF_LEVEL/, path);
  }
});
