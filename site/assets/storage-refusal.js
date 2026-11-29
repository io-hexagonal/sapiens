// SPDX-License-Identifier: AGPL-3.0-only
export function unlessTheBrowserRefuses(whatARefusalGives, useStorage) {
  try {
    return useStorage();
  } catch (refusal) {
    if (refusal instanceof DOMException) {
      return whatARefusalGives;
    }
    throw refusal;
  }
}
