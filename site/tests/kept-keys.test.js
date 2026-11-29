// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { keepKey, keepKeyInPlaceOfTheOneKept, keptKeyOf } from "../assets/kept-keys.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const { keptKey } = sharedFormatFixture("sealed-report-cases.json");
const [INVITATION_ID, READING_KEY, REPORT_KEY, INVITATION_DIGEST] = keptKey.split(".");
const ANOTHER_READING_KEY = "ISIjJCUmJygpKissLS4vMDEyMzQ1Njc4OTo7PD0-P0A";
const ANOTHER_INVITATION_ID = "AAECAwQFBgcICQoLDA0ODw";

function storageInMemory() {
  const entries = new Map();
  const storage = {
    setItem: (name, value) => entries.set(name, value),
    getItem: (name) => entries.get(name) ?? null,
  };
  return Object.assign(() => storage, { entries, ...storage });
}

function storageThatRefusesToStore() {
  return () => ({
    setItem() {
      throw new DOMException("The quota has been exceeded.", "QuotaExceededError");
    },
    getItem: () => null,
  });
}

function storageThatRefusesToBeReached() {
  return () => {
    throw new DOMException("The operation is insecure.", "SecurityError");
  };
}

function storageThatForgets() {
  return () => ({ setItem() {}, getItem: () => null });
}

test("a kept key is stored in one entry named after its invitation, as specified", () => {
  const storage = storageInMemory();
  assert.equal(keepKey(keptKey, storage), "kept");
  assert.deepEqual([...storage.entries], [[`sapiens.readingKey.${INVITATION_ID}`, keptKey]]);
});

test("a key that was kept is found by the id of its invitation, and by no other", () => {
  const storage = storageInMemory();
  keepKey(keptKey, storage);
  assert.equal(keptKeyOf(INVITATION_ID, storage), keptKey);
  assert.equal(keptKeyOf(ANOTHER_INVITATION_ID, storage), null);
});

test("the keys of two invitations are kept side by side", () => {
  const storage = storageInMemory();
  const another = [ANOTHER_INVITATION_ID, READING_KEY, REPORT_KEY, INVITATION_DIGEST].join(".");
  keepKey(keptKey, storage);
  keepKey(another, storage);
  assert.equal(keptKeyOf(INVITATION_ID, storage), keptKey);
  assert.equal(keptKeyOf(ANOTHER_INVITATION_ID, storage), another);
});

test("a key already kept for an invitation is not replaced by another one given under the same id, and the caller is told another is kept", () => {
  const storage = storageInMemory();
  const another = [INVITATION_ID, ANOTHER_READING_KEY, REPORT_KEY, INVITATION_DIGEST].join(".");
  keepKey(keptKey, storage);
  assert.equal(keepKey(another, storage), "anotherKeyIsKept");
  assert.equal(keptKeyOf(INVITATION_ID, storage), keptKey);
  assert.equal(keepKey(keptKey, storage), "kept");
});

test("a key is kept in place of the one kept only when that is asked for", () => {
  const storage = storageInMemory();
  const another = [INVITATION_ID, ANOTHER_READING_KEY, REPORT_KEY, INVITATION_DIGEST].join(".");
  keepKey(keptKey, storage);
  assert.equal(keepKeyInPlaceOfTheOneKept(another, storage), "kept");
  assert.equal(keptKeyOf(INVITATION_ID, storage), another);
  assert.equal(storage.entries.size, 1);
  assert.equal(keepKeyInPlaceOfTheOneKept("not a key", storage), "refused");
  assert.equal(keepKeyInPlaceOfTheOneKept(keptKey, storageThatRefusesToStore()), "refused");
});

test("an entry that is not a kept key is replaced by one that is", () => {
  const storage = storageInMemory();
  storage.setItem(`sapiens.readingKey.${INVITATION_ID}`, "something else");
  assert.equal(keepKey(keptKey, storage), "kept");
  assert.equal(keptKeyOf(INVITATION_ID, storage), keptKey);
});

test("what is not written as a kept key is not stored", () => {
  const storage = storageInMemory();
  for (const notAKeptKey of ["", "a.b.c.d", keptKey.slice(1), `${keptKey}.AA`, [INVITATION_ID, READING_KEY, REPORT_KEY].join("."), null]) {
    assert.equal(keepKey(notAKeptKey, storage), "refused");
  }
  assert.equal(storage.entries.size, 0);
});

test("a browser that refuses to store, or forgets at once, is said not to have kept the key", () => {
  assert.equal(keepKey(keptKey, storageThatRefusesToStore()), "refused");
  assert.equal(keepKey(keptKey, storageThatRefusesToBeReached()), "refused");
  assert.equal(keepKey(keptKey, storageThatForgets()), "refused");
});

test("a browser whose storage cannot be reached holds no key", () => {
  assert.equal(keptKeyOf(INVITATION_ID, storageThatRefusesToBeReached()), null);
});

test("a fault that is not the browser refusing is not passed over in silence", () => {
  const faulty = () => {
    throw new TypeError("not a refusal");
  };
  assert.throws(() => keptKeyOf(INVITATION_ID, faulty), TypeError);
});

test("an entry that is not a kept key, or is the key of another invitation, is no key", () => {
  const storage = storageInMemory();
  storage.setItem(`sapiens.readingKey.${INVITATION_ID}`, "something else");
  assert.equal(keptKeyOf(INVITATION_ID, storage), null);
  storage.setItem(`sapiens.readingKey.${ANOTHER_INVITATION_ID}`, keptKey);
  assert.equal(keptKeyOf(ANOTHER_INVITATION_ID, storage), null);
});
