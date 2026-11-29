// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { ADDRESS_THAT_LISTS_COMPANIES, listingOffer, listingRequestBody, listingRequestLink, listingRequestSubject } from "../assets/listing-request.js";
import { sampleInvitation } from "./samples.js";

const NORTHWIND = { company: "Northwind", interviewer: "Dana Okafor" };

function partsOf(draftLink) {
  const address = new URL(draftLink);
  return { protocol: address.protocol, recipient: address.pathname, subject: address.searchParams.get("subject"), body: address.searchParams.get("body") };
}

test("the request goes to the address that lists companies", () => {
  assert.equal(ADDRESS_THAT_LISTS_COMPANIES, "hello@hexagonal.io");
  const draft = partsOf(listingRequestLink(NORTHWIND));
  assert.equal(draft.protocol, "mailto:");
  assert.equal(draft.recipient, "hello@hexagonal.io");
});

test("the subject is the exact form the mail rule recognises", () => {
  assert.equal(listingRequestSubject("Northwind"), "List Northwind among the companies using Sapiens");
  assert.equal(partsOf(listingRequestLink(NORTHWIND)).subject, "List Northwind among the companies using Sapiens");
});

test("the body names the company and the interviewer, says the work address confirms them, and asks who can give permission", () => {
  const body = listingRequestBody(NORTHWIND);
  assert.match(body, /^Company: Northwind$/m);
  assert.match(body, /^Name: Dana Okafor$/m);
  assert.match(body, /writing from my work address, which is how Sapiens confirms that I am at Northwind\./);
  assert.match(body, /^Who can give permission to show the name and logo of Northwind .*:$/m);
  assert.equal(partsOf(listingRequestLink(NORTHWIND)).body, body.replaceAll("\n", "\r\n"));
});

test("the request says nothing of the candidate or of the invitation", () => {
  const invitation = sampleInvitation();
  const body = listingRequestBody({ company: invitation.company, interviewer: invitation.interviewer });
  for (const part of [invitation.title, invitation.id, invitation.policy, invitation.level, "candidate", "invitation"]) {
    assert.ok(!body.includes(part), part);
  }
});

test("a company name with characters that would break the address is percent-encoded", () => {
  const draftLink = listingRequestLink({ company: 'R&D "Labs" 50% + más? #1', interviewer: "Zoë" });
  assert.ok(draftLink.startsWith("mailto:hello@hexagonal.io?subject=List%20R%26D%20%22Labs%22%2050%25%20%2B%20m%C3%A1s%3F%20%231%20among%20the%20companies%20using%20Sapiens&body="));
  assert.equal(draftLink.split("&").length, 2);
  assert.equal(draftLink.split("?").length, 2);
  assert.doesNotMatch(draftLink, /[ "#+\n]/);
  assert.equal(partsOf(draftLink).subject, 'List R&D "Labs" 50% + más? #1 among the companies using Sapiens');
});

test("the offer in the dialog names the company and says asking only opens an email", () => {
  assert.equal(
    listingOffer("Northwind"),
    "Using Sapiens at Northwind? We would like to list Northwind among the companies that use it, with your permission. Asking opens an email in your mail app, for you to send from your work address.",
  );
});
