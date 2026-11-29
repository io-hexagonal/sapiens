// SPDX-License-Identifier: AGPL-3.0-only
import { profileAsText, profileFromText } from "./interviewer-profile.js";
import { unlessTheBrowserRefuses } from "./storage-refusal.js";

const NAME_OF_THE_ENTRY = "sapiens.interviewerProfile";

export function keepProfile(profile, storageOfThisBrowser = localStorageOfThisBrowser) {
  return unlessTheBrowserRefuses(false, () => {
    storageOfThisBrowser().setItem(nameOfEntry(), profileAsText(profile));
    return true;
  });
}

export function keptProfile(storageOfThisBrowser = localStorageOfThisBrowser) {
  return profileFromText(unlessTheBrowserRefuses(null, () => storageOfThisBrowser().getItem(nameOfEntry())));
}

export function forgetProfile(storageOfThisBrowser = localStorageOfThisBrowser) {
  return unlessTheBrowserRefuses(false, () => {
    storageOfThisBrowser().removeItem(nameOfEntry());
    return true;
  });
}

function localStorageOfThisBrowser() {
  return localStorage;
}

function nameOfEntry() {
  return NAME_OF_THE_ENTRY;
}
