// SPDX-License-Identifier: AGPL-3.0-only
import { addressHoldingCalendarFile, calendarFile, calendarFileName } from "./calendar.js";
import { copyLink, copyText } from "./clipboard.js";
import { startDatePicker } from "./date-picker.js";
import { listItems } from "./dom.js";
import { MOST_CHARACTERS_OF_AN_EMAIL_ADDRESS } from "./email-address.js";
import { FEWEST_MINUTES, MOST_CHARACTERS_SHOWN, MOST_MINUTES, encodeInvitation, joinLink } from "./invitation.js";
import { invitationFromAnswers } from "./invitation-form.js";
import { whereTheKeyIsKeptInWords } from "./kept-key-wording.js";
import { keepKey } from "./kept-keys.js";
import { listingOffer, listingRequestLink } from "./listing-request.js";
import { startLogoField } from "./logo-field.js";
import { mailDraftLink } from "./mail-draft.js";
import { keptKey, makeReadingKey, readingLink } from "./reading-key.js";
import { addressHoldingReadingLinkFile, readingLinkFile, readingLinkFileName } from "./reading-link-file.js";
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
const listingOfferWords = document.getElementById("listing-offer");
const askToBeListed = document.getElementById("ask-to-be-listed");
const linkStatus = document.getElementById("link-status");
const wordingStatus = document.getElementById("wording-status");
const readingLinkLine = document.getElementById("reading-link");
const readingLinkHint = document.getElementById("reading-link-hint");
const readingLinkFileLink = document.getElementById("reading-link-file");
const readingLinkStatus = document.getElementById("reading-link-status");

let whatWasMade = null;

startDatePicker(document.getElementById("date-picker"));
startTimeField(document.getElementById("time-field"));
startLogoField(document.getElementById("logo-field"));
holdAnswersToTheLimitsOfAnInvitation();
form.hidden = false;

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const answers = Object.fromEntries(new FormData(form));
  const madeKey = await makeReadingKey().catch(() => null);
  const { invitation, problems } = invitationFromAnswers(answers, madeKey?.reportKey);
  markAnswersWithAProblem(problems);
  if (invitation === null) {
    showProblems(problems);
  } else {
    const keyKeptForItsReport = keptKey({ invitationId: invitation.id, ...madeKey });
    showMadeInvitation(invitation, keyKeptForItsReport, keepKey(keyKeptForItsReport));
  }
});

document.getElementById("copy-link").addEventListener("click", () => sayWhetherItWasCopied(copyLink(whatWasMade.link), linkStatus, "The link was copied."));
document.getElementById("copy-reading-link").addEventListener("click", () => sayWhetherItWasCopied(copyText(readingLinkLine.textContent), readingLinkStatus, "The reading link was copied."));
document.getElementById("copy-wording").addEventListener("click", () => sayWhetherItWasCopied(copyText(wordingBox.value), wordingStatus, "The wording was copied."));
document.getElementById("close-made-invitation").addEventListener("click", () => madeInvitation.close());
madeInvitation.addEventListener("close", () => makeInvitationButton.focus());
wordingBox.addEventListener("input", offerTheWordingAsItStands);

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
  const link = joinLink(encodeInvitation(invitation), new URL("../join/", location.href).href);
  whatWasMade = { invitation, link };
  joinLinkLine.textContent = link;
  const linkThatOpensItsReport = readingLink(keyKeptForItsReport, new URL("../report/", location.href).href);
  readingLinkLine.textContent = linkThatOpensItsReport;
  readingLinkHint.textContent = whereTheKeyIsKeptInWords(isKeptInThisBrowser);
  readingLinkFileLink.href = addressHoldingReadingLinkFile(readingLinkFile({ invitation, readingLink: linkThatOpensItsReport }));
  readingLinkFileLink.download = readingLinkFileName(invitation);
  readingLinkStatus.textContent = "";
  wordingBox.value = suggestedWording(invitation, link);
  offerTheWordingAsItStands();
  listingOfferWords.textContent = listingOffer(invitation.company);
  askToBeListed.href = listingRequestLink({ company: invitation.company, interviewer: invitation.interviewer });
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

async function sayWhetherItWasCopied(copying, status, whatToSayAfterwards) {
  status.textContent = "";
  status.textContent = (await copying) ? whatToSayAfterwards : "This browser did not allow copying. Select the text and copy it by hand.";
}
