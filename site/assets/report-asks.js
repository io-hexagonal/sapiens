// SPDX-License-Identifier: AGPL-3.0-only
import { listingOffer, listingRequestLink } from "./listing-request.js";
import { repositoryAddressOfPagesSite } from "./repository.js";

let hasAskedForAStar = false;
let isListingOffered = false;

export function startAsks() {
  for (const control of document.querySelectorAll("[data-closes-the-asks]")) {
    control.addEventListener("click", () => document.getElementById("asks").close());
  }
  document.getElementById("star-on-github").addEventListener("click", offerListingAfterAStarOrClose);
}

export function offerAsksFor(report, findingSections) {
  offerListing(report);
  for (const finding of findingSections) {
    askForAStarOnceAFindingIsOpened(finding);
  }
}

function askForAStarOnceAFindingIsOpened(finding) {
  const repository = repositoryAddressOfPagesSite(location);
  if (repository === null) {
    return;
  }
  finding.addEventListener("toggle", () => {
    if (finding.open && !hasAskedForAStar) {
      hasAskedForAStar = true;
      document.getElementById("star-on-github").href = repository;
      showInTheAsks("star");
      document.getElementById("asks").showModal();
    }
  });
}

function offerListingAfterAStarOrClose() {
  if (isListingOffered) {
    showInTheAsks("listing-after-a-star");
    document.getElementById("listing-heading").focus();
  } else {
    document.getElementById("asks").close();
  }
}

function showInTheAsks(idOfTheAsk) {
  for (const ask of document.querySelectorAll("#asks > section")) {
    ask.hidden = ask.id !== idOfTheAsk;
  }
}

function offerListing(report) {
  isListingOffered = !report.session.isRehearsal && report.invitation !== null;
  document.getElementById("listing").hidden = !isListingOffered;
  if (!isListingOffered) {
    return;
  }
  const { company, interviewer } = report.invitation;
  for (const words of document.querySelectorAll("[data-listing-offer]")) {
    words.textContent = listingOffer(company);
  }
  for (const link of document.querySelectorAll("[data-asks-to-be-listed]")) {
    link.href = listingRequestLink({ company, interviewer });
  }
}
