// SPDX-License-Identifier: AGPL-3.0-only
import { mailtoLink } from "./mail-draft.js";

export const ADDRESS_THAT_LISTS_COMPANIES = "hello@hexagonal.io";

export function listingOffer(company) {
  return `Using Sapiens at ${company}? We would like to list ${company} among the companies that use it, with your permission. Asking opens an email in your mail app, for you to send from your work address.`;
}

export function listingRequestSubject(company) {
  return `List ${company} among the companies using Sapiens`;
}

export function listingRequestBody({ company, interviewer }) {
  return [
    "Hello,",
    "",
    `I use Sapiens for interviews at ${company}, and I would like ${company} to be listed among the companies that use it.`,
    "",
    `Company: ${company}`,
    `Name: ${interviewer}`,
    "",
    `I am writing from my work address, which is how Sapiens confirms that I am at ${company}.`,
    "",
    `Who can give permission to show the name and logo of ${company} (me, or someone else, with their address):`,
    "",
    interviewer,
  ].join("\n");
}

export function listingRequestLink({ company, interviewer }) {
  return mailtoLink({
    recipient: ADDRESS_THAT_LISTS_COMPANIES,
    subject: listingRequestSubject(company),
    body: listingRequestBody({ company, interviewer }),
  });
}
