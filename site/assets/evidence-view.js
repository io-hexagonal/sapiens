// SPDX-License-Identifier: AGPL-3.0-only
import { PILL_STYLE_OF_LEVEL } from "./evidence-wording.js";
import { markOfService, servicesInWords } from "./service-marks.js";

export function evidenceLine({ seen, measure, services = [] }) {
  return lineSaying(seen, services.length > 0 ? servicesMeasure(services) : textMeasure(measure ?? ""));
}

export function lineSaying(seen, measure) {
  const line = document.createElement("li");
  const said = document.createElement("span");
  said.className = "seen";
  said.textContent = seen;
  line.append(said, measure);
  return line;
}

export function textMeasure(text) {
  const measure = document.createElement("span");
  measure.className = "measure";
  measure.textContent = text;
  return measure;
}

export function writePill(pill, finding) {
  pill.textContent = finding.label;
  pill.className = `pill ${PILL_STYLE_OF_LEVEL[finding.level]}`;
}

function servicesMeasure(services) {
  const measure = document.createElement("span");
  measure.className = "measure services";
  measure.setAttribute("role", "img");
  measure.setAttribute("aria-label", servicesInWords(services));
  measure.append(...services.map((name) => serviceMark(markOfService(name))));
  return measure;
}

function serviceMark({ name, file, monogram }) {
  const mark = document.createElement(file === null ? "span" : "img");
  mark.className = file === null ? "service-mark plain" : "service-mark";
  if (file === null) {
    mark.textContent = monogram;
  } else {
    mark.src = new URL(file, import.meta.url).href;
    mark.alt = "";
  }
  mark.title = name;
  return mark;
}
