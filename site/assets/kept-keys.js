// SPDX-License-Identifier: AGPL-3.0-only
import { partsOfKeptKey } from "./reading-key.js";

const START_OF_THE_NAME_OF_AN_ENTRY = "sapiens.readingKey.";

export function keepKey(keptKey, storageOfThisBrowser = localStorageOfThisBrowser) {
  const parts = partsOfKeptKey(keptKey);
  if (parts === null) {
    return false;
  }
  const keyAlreadyKept = keptKeyOf(parts.invitationId, storageOfThisBrowser);
  if (keyAlreadyKept !== null) {
    return keyAlreadyKept === keptKey;
  }
  return unlessTheBrowserRefuses(false, () => {
    const storage = storageOfThisBrowser();
    storage.setItem(nameOfEntry(parts.invitationId), keptKey);
    return storage.getItem(nameOfEntry(parts.invitationId)) === keptKey;
  });
}

export function keptKeyOf(invitationId, storageOfThisBrowser = localStorageOfThisBrowser) {
  const keptKey = unlessTheBrowserRefuses(null, () => storageOfThisBrowser().getItem(nameOfEntry(invitationId)));
  return partsOfKeptKey(keptKey)?.invitationId === invitationId ? keptKey : null;
}

function localStorageOfThisBrowser() {
  return localStorage;
}

function unlessTheBrowserRefuses(whatARefusalGives, useStorage) {
  try {
    return useStorage();
  } catch (refusal) {
    if (refusal instanceof DOMException) {
      return whatARefusalGives;
    }
    throw refusal;
  }
}

function nameOfEntry(invitationId) {
  return `${START_OF_THE_NAME_OF_AN_ENTRY}${invitationId}`;
}
