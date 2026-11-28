// SPDX-License-Identifier: AGPL-3.0-only
import { WHAT_IS_NEVER_READ, whatIsObserved } from "./observation.js";
import { policyInWords } from "./policy.js";

export function suggestedWording(invitation, link) {
  return [
    `For "${invitation.title}", ${invitation.company} asks you to run Sapiens. It is a small app that runs on your computer for the length of the interview and reports which apps were running and how they behaved.`,
    "Sapiens is open source, so you, or anyone you trust, can inspect exactly what it does.",
    asList("What it observes:", whatIsObserved(invitation.level)),
    asList("What it never reads:", WHAT_IS_NEVER_READ),
    `Our policy for this interview: ${policyInWords(invitation.policy)}`,
    `When the session ends, Sapiens saves a report as a file on your computer. You read it first, and then you send it to ${invitation.interviewer}. Nothing is sent while the session runs. You can also rehearse alone beforehand: a rehearsal is sent to nobody.`,
    `To read the invitation and get ready, open this link:\n${link}`,
    "If you would rather not use it, reply to this message before the interview and we will talk about how to go ahead without it.",
  ].join("\n\n");
}

function asList(heading, items) {
  return [heading, ...items.map((item) => `- ${item}`)].join("\n");
}
