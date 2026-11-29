// SPDX-License-Identifier: AGPL-3.0-only
export function storageInMemory() {
  const entries = new Map();
  const storage = {
    setItem: (name, value) => entries.set(name, value),
    getItem: (name) => entries.get(name) ?? null,
    removeItem: (name) => entries.delete(name),
  };
  return Object.assign(() => storage, { entries, ...storage });
}
