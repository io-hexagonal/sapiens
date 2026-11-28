// SPDX-License-Identifier: AGPL-3.0-only
import { declineAdvice, howTheReportTravels } from "./consent.js";
import { fillSlots, fillWithEmphasis, hide, listItems, show, showImageOrHide } from "./dom.js";
import { appLink, decodeInvitation, payloadFromFragment } from "./invitation.js";
import { invitationRefusalInWords } from "./invitation-refusal.js";
import { sessionTimeInWords } from "./local-time.js";
import { WHAT_IS_NEVER_READ, whatIsObserved } from "./observation.js";
import { policyWithEmphasis } from "./policy.js";
import { downloadAddressOfPagesSite } from "./repository.js";

const payload = payloadFromFragment(location.hash);
const { invitation, refusal } = decodeInvitation(payload);

if (invitation === null) {
  showRefusal(refusal);
} else {
  showInvitation(invitation);
}

window.addEventListener("hashchange", () => location.reload());

function showInvitation(invitation) {
  const page = document.getElementById("invitation");
  fillSlots(page, {
    interviewer: invitation.interviewer,
    company: invitation.company,
    title: invitation.title,
    when: sessionTimeInWords(invitation.startsAt, invitation.minutes),
    "how-the-report-travels": howTheReportTravels(invitation),
    "decline-advice": declineAdvice(invitation),
  });
  fillWithEmphasis(document.getElementById("policy"), policyWithEmphasis(invitation.policy));
  showImageOrHide(document.getElementById("company-logo"), invitation.logo);
  showWhatIsObservedAndNeverRead(whatIsObserved(invitation.level), WHAT_IS_NEVER_READ);
  document.getElementById("open-in-app").href = appLink(payload);
  linkToTheDownloadWhenItsAddressIsKnown();
  show(page);
}

function showWhatIsObservedAndNeverRead(observed, neverRead) {
  document.getElementById("observed").replaceChildren(...listItems(observed));
  document.getElementById("never-read").replaceChildren(...listItems(neverRead));
  document.getElementById("observation").style.setProperty("--rows", Math.max(observed.length, neverRead.length));
}

function linkToTheDownloadWhenItsAddressIsKnown() {
  const downloadAddress = downloadAddressOfPagesSite(location);
  if (downloadAddress === null) {
    return;
  }
  document.getElementById("download").href = downloadAddress;
  document.getElementById("download-in-words").href = downloadAddress;
  hide(document.getElementById("download-by-asking"));
  show(document.getElementById("download-by-link"));
}

function showRefusal(refusal) {
  const page = document.getElementById("refusal");
  const words = invitationRefusalInWords(refusal);
  fillSlots(page, { "what-is-wrong": words.whatIsWrong, "what-to-do": words.whatToDo });
  document.title = "This invitation could not be read. Sapiens";
  show(page);
}
