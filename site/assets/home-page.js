// SPDX-License-Identifier: AGPL-3.0-only
import { SAMPLE_ON_THE_PAGE, sampleAfter, saidOfSample } from "./home-page-samples.js";
import { monogramOf } from "./monogram.js";

const MILLISECONDS_A_SAMPLE_IS_SHOWN = 6000;
const MILLISECONDS_OF_THE_FADE = 450;

const specimen = document.querySelector(".specimen");
const title = specimen.querySelector(".specimen-title");
const summary = specimen.querySelector(".sub span");
const logoOnThePage = specimen.querySelector(".sub .company-logo");
const appIcon = specimen.querySelector(".finding .app-icon");
const appName = specimen.querySelector(".finding .name").firstChild;
const question = specimen.querySelector(".reading-help .ask");
const whatChanges = [title, summary.parentElement, appIcon, appName.parentElement, question];
const wordsOnThePage = { summary: summary.textContent, question: question.textContent };
const plainLogo = document.createElement("span");
plainLogo.className = "company-logo plain";
plainLogo.hidden = true;
logoOnThePage.after(plainLogo);

let shown = SAMPLE_ON_THE_PAGE;

if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
  setInterval(() => fadeTo(sampleAfter(shown)), MILLISECONDS_A_SAMPLE_IS_SHOWN);
}

function fadeTo(sample) {
  for (const element of whatChanges) {
    element.classList.add("is-changing");
  }
  setTimeout(() => {
    show(sample);
    for (const element of whatChanges) {
      element.classList.remove("is-changing");
    }
  }, MILLISECONDS_OF_THE_FADE);
}

function show(sample) {
  shown = sample;
  title.textContent = sample.title;
  summary.textContent = saidOfSample(wordsOnThePage.summary, sample);
  question.textContent = saidOfSample(wordsOnThePage.question, sample);
  appName.textContent = sample.appName;
  appIcon.textContent = monogramOf(sample.appName);
  appIcon.setAttribute("aria-label", sample.appName);
  logoOnThePage.hidden = sample !== SAMPLE_ON_THE_PAGE;
  plainLogo.hidden = sample === SAMPLE_ON_THE_PAGE;
  plainLogo.textContent = monogramOf(sample.company);
}
