// SPDX-License-Identifier: AGPL-3.0-only
import { addressHoldingCalendarFile, calendarFile, calendarFileName } from "./calendar.js";
import { copyLink, copyText } from "./clipboard.js";
import { startDatePicker } from "./date-picker.js";
import { listItems } from "./dom.js";
import { MOST_CHARACTERS_OF_AN_EMAIL_ADDRESS } from "./email-address.js";
import { FEWEST_MINUTES, MOST_CHARACTERS_SHOWN, MOST_MINUTES, encodeInvitation, linkTheInterviewerSends } from "./invitation.js";
import { profileFromAnswers } from "./interviewer-profile.js";
import { invitationFromAnswers } from "./invitation-form.js";
import { whereTheKeyIsKeptInWords, whetherTheKeyIsSavedInWords } from "./kept-key-wording.js";
import { KEEPING, keepKey } from "./kept-keys.js";
import { forgetProfile, keepProfile, keptProfile } from "./kept-profile.js";
import { startLogoField } from "./logo-field.js";
import { mailDraftLink } from "./mail-draft.js";
import { keptKeyOfInvitation, makeReadingKey } from "./reading-key.js";
import { addressHoldingReadingKeyFile, readingKeyFile, readingKeyFileName } from "./reading-key-file.js";
import { startTimeField } from "./time-field.js";
import { suggestedWording } from "./wording.js";

const CONTROLS_THAT_SHOW_AN_ANSWER = 'input:not([type="hidden"]), [data-answer]';
const ANSWERS_SHOWN_TO_THE_CANDIDATE = "[data-shown-to-the-candidate]";

const form = document.getElementById("invitation-form");
const makeInvitationButton = document.getElementById("make-invitation");
const problemList = document.getElementById("problems");
const madeInvitation = document.getElementById("made-invitation");
const joinLinkLine = document.getElementById("join-link");
const wordingBox = document.getElementById("wording");
const mailDraft = document.getElementById("open-in-mail");
const calendarFileLink = document.getElementById("calendar-file");
const linkStatus = document.getElementById("link-status");
const wordingStatus = document.getElementById("wording-status");
const readingKeyLine = document.getElementById("reading-key");
const readingKeyHint = document.getElementById("reading-key-hint");
const readingKeyFileLink = document.getElementById("reading-key-file");
const readingKeyStatus = document.getElementById("reading-key-status");
const readingKeySaved = document.getElementById("reading-key-saved");
const profileKeptNote = document.getElementById("profile-kept");

let whatWasMade = null;
let answersItWasMadeFrom = null;

startDatePicker(document.getElementById("date-picker"));
startTimeField(document.getElementById("time-field"));
const logoField = startLogoField(document.getElementById("logo-field"));
holdAnswersToTheLimitsOfAnInvitation();
fillInTheProfileKept();
form.hidden = false;

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const answers = Object.fromEntries(new FormData(form));
  if (whatWasMade !== null && JSON.stringify(answers) === answersItWasMadeFrom) {
    madeInvitation.showModal();
    return;
  }
  const madeKey = await makeReadingKey().catch(() => null);
  const { invitation, problems } = invitationFromAnswers(answers, madeKey?.reportKey);
  markAnswersWithAProblem(problems);
  if (invitation === null) {
    showProblems(problems);
  } else {
    const keyKeptForItsReport = await keptKeyOfInvitation(invitation, madeKey.readingKey);
    showMadeInvitation(invitation, keyKeptForItsReport, keepKey(keyKeptForItsReport) === KEEPING.kept);
    answersItWasMadeFrom = JSON.stringify(answers);
    profileKeptNote.hidden = !keepProfile(profileFromAnswers(answers));
  }
});

document.getElementById("copy-link").addEventListener("click", () => sayWhetherItWasCopied(copyLink(whatWasMade.link), linkStatus, "The link was copied."));
document.getElementById("copy-reading-key").addEventListener("click", async () => {
  const copying = copyText(readingKeyLine.textContent);
  sayWhetherItWasCopied(copying, readingKeyStatus, "The reading key was copied. Paste it somewhere only you can reach.");
  if (await copying) {
    sayWhetherTheKeyIsSaved(true);
  }
});
readingKeyFileLink.addEventListener("click", () => sayWhetherTheKeyIsSaved(true));
document.getElementById("copy-wording").addEventListener("click", () => sayWhetherItWasCopied(copyText(wordingBox.value), wordingStatus, "The wording was copied."));
document.getElementById("close-made-invitation").addEventListener("click", () => madeInvitation.close());
madeInvitation.addEventListener("close", () => makeInvitationButton.focus());
wordingBox.addEventListener("input", offerTheWordingAsItStands);

document.getElementById("forget-profile").addEventListener("click", () => {
  forgetProfile();
  profileKeptNote.hidden = true;
});

function fillInTheProfileKept() {
  const profile = keptProfile();
  if (profile === null || Object.keys(profile).length === 0) {
    return;
  }
  for (const [name, answer] of Object.entries(profile)) {
    fillIn(name, answer);
  }
  profileKeptNote.hidden = false;
}

function fillIn(name, answer) {
  if (name === "logo") {
    logoField.show(answer);
  } else {
    form.elements[name].value = answer;
  }
}

function holdAnswersToTheLimitsOfAnInvitation() {
  for (const answer of form.querySelectorAll(ANSWERS_SHOWN_TO_THE_CANDIDATE)) {
    answer.maxLength = MOST_CHARACTERS_SHOWN;
  }
  form.elements.email.maxLength = MOST_CHARACTERS_OF_AN_EMAIL_ADDRESS;
  form.elements.minutes.min = FEWEST_MINUTES;
  form.elements.minutes.max = MOST_MINUTES;
}

function markAnswersWithAProblem(problems) {
  const answersWithAProblem = problems.flatMap((problem) => problem.answers);
  for (const control of form.querySelectorAll(CONTROLS_THAT_SHOW_AN_ANSWER)) {
    if (answersWithAProblem.includes(control.dataset.answer ?? control.name)) {
      control.setAttribute("aria-invalid", "true");
      control.setAttribute("aria-describedby", problemList.id);
    } else {
      control.removeAttribute("aria-invalid");
      control.removeAttribute("aria-describedby");
    }
  }
}

function showProblems(problems) {
  problemList.replaceChildren(...listItems(problems.map((problem) => problem.message)));
  problemList.hidden = false;
  form.querySelector("[aria-invalid]")?.focus({ preventScroll: true });
  problemList.scrollIntoView({ block: "nearest" });
}

function showMadeInvitation(invitation, keyKeptForItsReport, isKeptInThisBrowser) {
  const link = linkTheInterviewerSends(encodeInvitation(invitation), new URL("../join/", location.href).href);
  whatWasMade = { invitation, link, isKeptInThisBrowser };
  joinLinkLine.textContent = link;
  readingKeyLine.textContent = keyKeptForItsReport;
  readingKeyHint.textContent = whereTheKeyIsKeptInWords(isKeptInThisBrowser);
  readingKeyFileLink.href = addressHoldingReadingKeyFile(readingKeyFile({ invitation, keptKey: keyKeptForItsReport }));
  readingKeyFileLink.download = readingKeyFileName(invitation);
  readingKeyStatus.textContent = "";
  sayWhetherTheKeyIsSaved(false);
  wordingBox.value = suggestedWording(invitation, link);
  offerTheWordingAsItStands();
  linkStatus.textContent = "";
  wordingStatus.textContent = "";
  problemList.hidden = true;
  madeInvitation.showModal();
}

function offerTheWordingAsItStands() {
  const { invitation, link } = whatWasMade;
  mailDraft.href = mailDraftLink({ title: invitation.title, wording: wordingBox.value, link });
  const file = calendarFile({ invitation, link, description: wordingBox.value, createdAt: new Date() });
  calendarFileLink.href = addressHoldingCalendarFile(file);
  calendarFileLink.download = calendarFileName(invitation);
}

function sayWhetherTheKeyIsSaved(isSaved) {
  readingKeySaved.textContent = whetherTheKeyIsSavedInWords({ isSaved, isKeptInThisBrowser: whatWasMade.isKeptInThisBrowser });
  readingKeySaved.classList.toggle("is-not-done", !isSaved);
}

async function sayWhetherItWasCopied(copying, status, whatToSayAfterwards) {
  status.textContent = "";
  status.textContent = (await copying) ? whatToSayAfterwards : "This browser did not allow copying. Select the text and copy it by hand.";
}
