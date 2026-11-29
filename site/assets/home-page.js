// SPDX-License-Identifier: AGPL-3.0-only
import { SAMPLE_ON_THE_PAGE, sampleAfter, saidOfSample } from "./home-page-samples.js";
import { monogramOf } from "./monogram.js";

const MILLISECONDS_A_SAMPLE_IS_SHOWN = 6000;
const MILLISECONDS_BY_WHICH_THE_SLIDE_HAS_ENDED = 1000;

const stage = document.querySelector(".specimen-stage");
const windowOnThePage = stage.querySelector(".glass");
const wordsOnThePage = {
  summary: summaryOf(windowOnThePage).textContent,
  question: questionOf(windowOnThePage).textContent,
};
const plainLogo = document.createElement("span");
plainLogo.className = "company-logo plain";
plainLogo.hidden = true;
windowOnThePage.querySelector(".sub .company-logo").after(plainLogo);

let shown = SAMPLE_ON_THE_PAGE;
let windowShown = windowOnThePage;

if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
  setInterval(() => slideIn(sampleAfter(shown)), MILLISECONDS_A_SAMPLE_IS_SHOWN);
}

function slideIn(sample) {
  const leaving = windowShown;
  const arriving = leaving.cloneNode(true);
  write(sample, arriving);
  arriving.classList.add("is-arriving");
  stage.append(arriving);
  arriving.getBoundingClientRect();
  arriving.classList.add("is-settling");
  leaving.classList.add("is-leaving");
  setTimeout(() => {
    leaving.remove();
    arriving.classList.remove("is-arriving", "is-settling");
  }, MILLISECONDS_BY_WHICH_THE_SLIDE_HAS_ENDED);
  shown = sample;
  windowShown = arriving;
}

function write(sample, sampleWindow) {
  const isTheSampleOnThePage = sample === SAMPLE_ON_THE_PAGE;
  const [logoOnThePage, logoOfItsFirstLetter] = sampleWindow.querySelectorAll(".sub .company-logo");
  const appIcon = sampleWindow.querySelector(".finding .app-icon");
  sampleWindow.querySelector(".specimen-title").textContent = sample.title;
  summaryOf(sampleWindow).textContent = saidOfSample(wordsOnThePage.summary, sample);
  questionOf(sampleWindow).textContent = saidOfSample(wordsOnThePage.question, sample);
  sampleWindow.querySelector(".finding .name").firstChild.textContent = sample.appName;
  appIcon.textContent = monogramOf(sample.appName);
  appIcon.setAttribute("aria-label", sample.appName);
  logoOnThePage.hidden = !isTheSampleOnThePage;
  logoOfItsFirstLetter.hidden = isTheSampleOnThePage;
  logoOfItsFirstLetter.textContent = monogramOf(sample.company);
}

function summaryOf(sampleWindow) {
  return sampleWindow.querySelector(".sub > span:last-child");
}

function questionOf(sampleWindow) {
  return sampleWindow.querySelector(".reading-help .ask");
}
