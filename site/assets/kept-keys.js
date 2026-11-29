// SPDX-License-Identifier: AGPL-3.0-only
import { partsOfKeptKey } from "./reading-key.js";

const START_OF_THE_NAME_OF_AN_ENTRY = "sapiens.readingKey.";

export const KEEPING = Object.freeze({ kept: "kept", anotherKeyIsKept: "anotherKeyIsKept", refused: "refused" });

export function keepKey(keptKey, storageOfThisBrowser = localStorageOfThisBrowser) {
  const parts = partsOfKeptKey(keptKey);
  if (parts === null) {
    return KEEPING.refused;
  }
  const keyAlreadyKept = keptKeyOf(parts.invitationId, storageOfThisBrowser);
  if (keyAlreadyKept !== null) {
    return keyAlreadyKept === keptKey ? KEEPING.kept : KEEPING.anotherKeyIsKept;
  }
  return store(keptKey, parts.invitationId, storageOfThisBrowser);
}

export function keepKeyInPlaceOfTheOneKept(keptKey, storageOfThisBrowser = localStorageOfThisBrowser) {
  const parts = partsOfKeptKey(keptKey);
  return parts === null ? KEEPING.refused : store(keptKey, parts.invitationId, storageOfThisBrowser);
}

export function keptKeyOf(invitationId, storageOfThisBrowser = localStorageOfThisBrowser) {
  const keptKey = unlessTheBrowserRefuses(null, () => storageOfThisBrowser().getItem(nameOfEntry(invitationId)));
  return partsOfKeptKey(keptKey)?.invitationId === invitationId ? keptKey : null;
}

function store(keptKey, invitationId, storageOfThisBrowser) {
  return unlessTheBrowserRefuses(KEEPING.refused, () => {
    const storage = storageOfThisBrowser();
    storage.setItem(nameOfEntry(invitationId), keptKey);
    return storage.getItem(nameOfEntry(invitationId)) === keptKey ? KEEPING.kept : KEEPING.refused;
  });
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
