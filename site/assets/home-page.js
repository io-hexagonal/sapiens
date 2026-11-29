// SPDX-License-Identifier: AGPL-3.0-only
import { NO_PICTURE_AND_NO_SOUND_READ, PILL_STYLE_OF_LEVEL } from "./evidence-wording.js";
import { SAMPLE_ON_THE_PAGE, SAMPLES, saidOfSample } from "./home-page-samples.js";
import { monogramOf } from "./monogram.js";
import { readingHelpOfCameraAndMicrophone } from "./reading-help.js";
import { markOfService, servicesInWords } from "./service-marks.js";

const MILLISECONDS_A_SAMPLE_IS_ON_TOP = 7500;
const PLACES_IN_THE_DECK = ["is-on-top", "is-second", "is-third"];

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

const deck = SAMPLES.map((sample) => {
  const sampleWindow = sample === SAMPLE_ON_THE_PAGE ? windowOnThePage : windowOnThePage.cloneNode(true);
  write(sample, sampleWindow);
  return sampleWindow;
});
stage.classList.add("is-a-deck");
stage.append(...deck);
let placesDealt = 0;
lay();

if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
  let turning = turnTheDeck();
  const hold = () => clearInterval(turning);
  const letGo = () => {
    clearInterval(turning);
    turning = turnTheDeck();
  };
  stage.addEventListener("pointerenter", hold);
  stage.addEventListener("pointerleave", letGo);
  stage.addEventListener("focusin", hold);
  stage.addEventListener("focusout", letGo);
}

function turnTheDeck() {
  return setInterval(() => {
    placesDealt += 1;
    lay();
  }, MILLISECONDS_A_SAMPLE_IS_ON_TOP);
}

function lay() {
  deck.forEach((sampleWindow, index) => {
    const place = remainderNeverBelowZero(index - placesDealt, deck.length);
    sampleWindow.classList.remove(...PLACES_IN_THE_DECK);
    sampleWindow.classList.add(PLACES_IN_THE_DECK[place]);
    sampleWindow.toggleAttribute("inert", place !== 0);
    sampleWindow.setAttribute("aria-hidden", place === 0 ? "false" : "true");
  });
}

function remainderNeverBelowZero(dividend, divisor) {
  return ((dividend % divisor) + divisor) % divisor;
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
  if (!isTheSampleOnThePage) {
    logoOfItsFirstLetter.style.background = sample.colourOfItsLogo;
    writeWhatWasFound(sample, sampleWindow);
  }
}

function writeWhatWasFound(sample, sampleWindow) {
  const appsWithNothingFound = sampleWindow.querySelector(".ledger.others");
  sampleWindow.querySelector(".app-row .use").textContent = sample.covered;
  appsWithNothingFound.replaceChildren(...sample.appsWithNothingFound.map(({ name, use }) => line(name, textMeasure(use))));
  if (sample.cameraAndMicrophone === undefined) {
    writeFinding(sample, sampleWindow);
  } else {
    writeCameraAndMicrophone(sample.cameraAndMicrophone, sampleWindow);
  }
}

function writeFinding(sample, sampleWindow) {
  sampleWindow.querySelector(".finding .use").textContent = sample.use;
  writePill(sampleWindow.querySelector(".finding .pill"), sample.finding);
  sampleWindow.querySelector(".finding .ledger").replaceChildren(...sample.evidence.map(evidenceLine));
}

function writeCameraAndMicrophone({ finding, lines }, sampleWindow) {
  const stated = sampleWindow.querySelector(".finding");
  const { question, worthKnowing } = readingHelpOfCameraAndMicrophone(finding);
  stated.classList.add("camera-and-microphone");
  stated.querySelector(".app-icon").remove();
  stated.querySelector(".name").firstChild.textContent = "Camera and microphone";
  stated.querySelector(".use").textContent = NO_PICTURE_AND_NO_SOUND_READ;
  writePill(stated.querySelector(".pill"), finding);
  stated.querySelector(".ledger").replaceChildren(...lines.map(deviceLine));
  questionOf(sampleWindow).textContent = question;
  stated.append(worthKnowingHelp(stated, worthKnowing));
}

function writePill(pill, finding) {
  pill.textContent = finding.label;
  pill.className = `pill ${PILL_STYLE_OF_LEVEL[finding.level]}`;
}

function worthKnowingHelp(stated, worthKnowing) {
  const help = stated.querySelector(".reading-help").cloneNode(true);
  const line = help.querySelector(".ask");
  help.querySelector(".who").textContent = "Worth knowing";
  line.removeAttribute("class");
  line.textContent = worthKnowing;
  return help;
}

function deviceLine({ of, seen, measure }) {
  const item = line(seen, textMeasure(measure));
  const whose = document.createElement("span");
  whose.className = "of";
  whose.textContent = of;
  item.querySelector(".seen").prepend(whose);
  return item;
}

function evidenceLine({ seen, measure = "", services = [] }) {
  return line(seen, services.length > 0 ? servicesMeasure(services) : textMeasure(measure));
}

function line(seen, measure) {
  const item = document.createElement("li");
  const said = document.createElement("span");
  said.className = "seen";
  said.textContent = seen;
  item.append(said, measure);
  return item;
}

function textMeasure(text) {
  const measure = document.createElement("span");
  measure.className = "measure";
  measure.textContent = text;
  return measure;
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
  mark.title = name;
  if (file === null) {
    mark.textContent = monogram;
  } else {
    mark.src = new URL(file, import.meta.url).href;
    mark.alt = "";
  }
  return mark;
}

function summaryOf(sampleWindow) {
  return sampleWindow.querySelector(".sub > span:last-child");
}

function questionOf(sampleWindow) {
  return sampleWindow.querySelector(".reading-help .ask");
}
