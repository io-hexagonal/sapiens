// SPDX-License-Identifier: AGPL-3.0-only
import { fillSlots, hide, listItems, show } from "./dom.js";
import { appLink, decodeInvitation, payloadFromFragment } from "./invitation.js";
import { sessionTimeInWords } from "./local-time.js";
import { WHAT_IS_NEVER_READ, whatIsObserved } from "./observation.js";
import { policyInWords } from "./policy.js";
import { releasesAddressOfPagesSite } from "./repository.js";

const SEND_IT_AGAIN = "Open the whole link from the message or calendar invite you were sent. If it still does not open, ask the person who invited you to send it again.";

const REFUSAL_IN_WORDS = {
  missing: {
    whatIsWrong: "This page shows an invitation, and the link that brought you here did not carry one.",
    whatToDo: SEND_IT_AGAIN,
  },
  unreadable: {
    whatIsWrong: "The invitation in this link could not be read. Part of the link may be missing or changed.",
    whatToDo: SEND_IT_AGAIN,
  },
  unknownVersion: {
    whatIsWrong: "This invitation was made for a different version of Sapiens from the one this page understands.",
    whatToDo: "Ask the person who invited you to make a new invitation and send it again.",
  },
  invalid: {
    whatIsWrong: "The invitation in this link does not follow the format Sapiens expects, so it was refused.",
    whatToDo: "Ask the person who invited you to make a new invitation and send it again.",
  },
};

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
    policy: policyInWords(invitation.policy),
  });
  document.getElementById("observed").replaceChildren(...listItems(whatIsObserved(invitation.level)));
  document.getElementById("never-read").replaceChildren(...listItems(WHAT_IS_NEVER_READ));
  document.getElementById("open-in-app").href = appLink(payload);
  linkToReleasesWhenTheAddressIsKnown();
  show(page);
}

function linkToReleasesWhenTheAddressIsKnown() {
  const releasesAddress = releasesAddressOfPagesSite(location);
  if (releasesAddress === null) {
    return;
  }
  document.getElementById("releases").href = releasesAddress;
  hide(document.getElementById("download-by-asking"));
  show(document.getElementById("download-by-link"));
}

function showRefusal(refusal) {
  const page = document.getElementById("refusal");
  const words = REFUSAL_IN_WORDS[refusal.reason];
  fillSlots(page, { "what-is-wrong": words.whatIsWrong, "what-to-do": words.whatToDo });
  document.title = "This invitation could not be read. Sapiens";
  show(page);
}
