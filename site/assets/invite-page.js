// SPDX-License-Identifier: AGPL-3.0-only
import { calendarFile, calendarFileName } from "./calendar.js";
import { listItems } from "./dom.js";
import { encodeInvitation, joinLink } from "./invitation.js";
import { invitationFromAnswers } from "./invitation-form.js";
import { suggestedWording } from "./wording.js";

const form = document.getElementById("invitation-form");
const makeInvitationButton = document.getElementById("make-invitation");
const problemList = document.getElementById("problems");
const madeInvitation = document.getElementById("made-invitation");
const joinLinkBox = document.getElementById("join-link");
const wordingBox = document.getElementById("wording");
const calendarFileLink = document.getElementById("calendar-file");
const linkStatus = document.getElementById("link-status");
const wordingStatus = document.getElementById("wording-status");

let whatWasMade = null;

form.hidden = false;

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const { invitation, problems } = invitationFromAnswers(Object.fromEntries(new FormData(form)));
  markAnswersWithAProblem(problems);
  if (invitation === null) {
    showProblems(problems);
  } else {
    showMadeInvitation(invitation);
  }
});

document.getElementById("copy-link").addEventListener("click", () => copy(joinLinkBox.textContent, linkStatus, "The link was copied."));
document.getElementById("copy-wording").addEventListener("click", () => copy(wordingBox.value, wordingStatus, "The wording was copied."));
wordingBox.addEventListener("input", offerCalendarFileWithTheWordingAsItStands);

function markAnswersWithAProblem(problems) {
  const answersWithAProblem = problems.flatMap((problem) => problem.answers);
  for (const input of form.querySelectorAll("input")) {
    if (answersWithAProblem.includes(input.name)) {
      input.setAttribute("aria-invalid", "true");
      input.setAttribute("aria-describedby", problemList.id);
    } else {
      input.removeAttribute("aria-invalid");
      input.removeAttribute("aria-describedby");
    }
  }
}

function showProblems(problems) {
  problemList.replaceChildren(...listItems(problems.map((problem) => problem.message)));
  showEitherTheMadeInvitationOrTheProblems({ wasMade: false });
  form.querySelector("[aria-invalid]").focus({ preventScroll: true });
  problemList.scrollIntoView({ block: "nearest" });
}

function showMadeInvitation(invitation) {
  const link = joinLink(encodeInvitation(invitation), new URL("../join/", location.href).href);
  whatWasMade = { invitation, link };
  joinLinkBox.textContent = link;
  wordingBox.value = suggestedWording(invitation, link);
  offerCalendarFileWithTheWordingAsItStands();
  linkStatus.textContent = "";
  wordingStatus.textContent = "";
  showEitherTheMadeInvitationOrTheProblems({ wasMade: true });
  madeInvitation.focus();
}

function showEitherTheMadeInvitationOrTheProblems({ wasMade }) {
  madeInvitation.hidden = !wasMade;
  problemList.hidden = wasMade;
  makeInvitationButton.classList.toggle("light", !wasMade);
  makeInvitationButton.classList.toggle("light-quiet", wasMade);
}

function offerCalendarFileWithTheWordingAsItStands() {
  const { invitation, link } = whatWasMade;
  URL.revokeObjectURL(calendarFileLink.href);
  const file = new Blob([calendarFile({ invitation, link, description: wordingBox.value, createdAt: new Date() })], { type: "text/calendar" });
  calendarFileLink.href = URL.createObjectURL(file);
  calendarFileLink.download = calendarFileName(invitation);
}

async function copy(text, status, whatToSayAfterwards) {
  status.textContent = "";
  try {
    await navigator.clipboard.writeText(text);
    status.textContent = whatToSayAfterwards;
  } catch {
    status.textContent = "This browser did not allow copying. Select the text and copy it by hand.";
  }
}
