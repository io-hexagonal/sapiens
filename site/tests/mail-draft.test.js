// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { mailDraftLink, mailtoLink } from "../assets/mail-draft.js";
import { suggestedWording } from "../assets/wording.js";
import { sampleInvitation } from "./samples.js";

const LINK = "https://example.org/join/#PAYLOAD";

function partsOf(draftLink) {
  const address = new URL(draftLink);
  return { protocol: address.protocol, recipient: address.pathname, subject: address.searchParams.get("subject"), body: address.searchParams.get("body") };
}

test("the draft has no recipient, a subject that names the interview, and the wording as its body", () => {
  const draft = partsOf(mailDraftLink({ title: "Senior engineer interview", wording: "Hello.", link: LINK }));
  assert.equal(draft.protocol, "mailto:");
  assert.equal(draft.recipient, "");
  assert.equal(draft.subject, 'Sapiens for "Senior engineer interview"');
  assert.equal(draft.body, `Hello.\r\n\r\n${LINK}`);
});

test("the link follows wording that no longer holds it", () => {
  const draft = partsOf(mailDraftLink({ title: "Interview", wording: "Please run Sapiens.\n\nThank you.\n\n", link: LINK }));
  assert.equal(draft.body, `Please run Sapiens.\r\n\r\nThank you.\r\n\r\n${LINK}`);
});

test("the link is not said twice when the wording still holds it", () => {
  const wording = suggestedWording(sampleInvitation(), LINK);
  const draft = partsOf(mailDraftLink({ title: "Interview", wording, link: LINK }));
  assert.equal(draft.body.split(LINK).length - 1, 1);
  assert.equal(draft.body, wording.replaceAll("\n", "\r\n"));
});

test("wording left empty leaves a draft that is the link alone", () => {
  assert.equal(partsOf(mailDraftLink({ title: "Interview", wording: "  \n", link: LINK })).body, LINK);
});

test("line breaks of every kind are sent as the pair mail expects", () => {
  const draftLink = mailDraftLink({ title: "Interview", wording: `one\ntwo\r\nthree\rfour ${LINK}`, link: LINK });
  assert.ok(draftLink.includes("body=one%0D%0Atwo%0D%0Athree%0D%0Afour%20"));
  assert.doesNotMatch(draftLink, /%0A%0A|%0D%0D|(?<!%0D)%0A|%0D(?!%0A)/);
});

test("characters that would break the address are percent-encoded", () => {
  const draftLink = mailDraftLink({ title: 'R&D "lead" 50% + más?', wording: `a&b=c #d + e ü ${LINK}`, link: LINK });
  assert.ok(draftLink.startsWith("mailto:?subject=Sapiens%20for%20%22R%26D%20%22lead%22%2050%25%20%2B%20m%C3%A1s%3F%22&body="));
  assert.ok(draftLink.includes("a%26b%3Dc%20%23d%20%2B%20e%20%C3%BC%20https%3A%2F%2Fexample.org%2Fjoin%2F%23PAYLOAD"));
  assert.equal(draftLink.split("&").length, 2);
  assert.doesNotMatch(draftLink, /[ "#+]/);
});

test("a draft to a recipient names the recipient before its subject and body", () => {
  const draft = partsOf(mailtoLink({ recipient: "someone@example.org", subject: "A & B", body: "one\ntwo" }));
  assert.equal(draft.recipient, "someone@example.org");
  assert.equal(draft.subject, "A & B");
  assert.equal(draft.body, "one\r\ntwo");
});
