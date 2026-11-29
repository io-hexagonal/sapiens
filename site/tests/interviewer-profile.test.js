// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { profileAsText, profileFromAnswers, profileFromText } from "../assets/interviewer-profile.js";
import { forgetProfile, keepProfile, keptProfile } from "../assets/kept-profile.js";

const ANSWERS = {
  interviewer: "Dana Okafor",
  company: "Northwind",
  email: "dana.okafor@northwind.example",
  logo: "data:image/png;base64,AAAA",
  title: "Senior engineer interview",
  date: "2026-12-04",
  time: "10:00",
  minutes: "45",
  policy: "notAllowed",
  level: "full",
};

const PROFILE = {
  interviewer: "Dana Okafor",
  company: "Northwind",
  email: "dana.okafor@northwind.example",
  logo: "data:image/png;base64,AAAA",
  minutes: "45",
  policy: "notAllowed",
  level: "full",
};

function storageInMemory() {
  const entries = new Map();
  const storage = {
    setItem: (name, value) => entries.set(name, value),
    getItem: (name) => entries.get(name) ?? null,
    removeItem: (name) => entries.delete(name),
  };
  return Object.assign(() => storage, { entries });
}

function storageThatRefuses() {
  const refuse = () => {
    throw new DOMException("The operation is insecure.", "SecurityError");
  };
  return () => ({ setItem: refuse, getItem: refuse, removeItem: refuse });
}

test("a profile is who the interviewer is and their usual settings, and nothing of one interview", () => {
  assert.deepEqual(profileFromAnswers(ANSWERS), PROFILE);
});

test("an answer left empty, too long or outside its choices is not kept", () => {
  assert.deepEqual(profileFromAnswers({ ...ANSWERS, logo: "", policy: "sometimes", company: "N".repeat(2049) }), {
    interviewer: "Dana Okafor",
    email: "dana.okafor@northwind.example",
    minutes: "45",
    level: "full",
  });
  assert.deepEqual(profileFromAnswers({ interviewer: 7, company: null }), {});
});

test("a profile reads back from its text, and text that is no profile reads as none", () => {
  assert.deepEqual(profileFromText(profileAsText(ANSWERS)), PROFILE);
  assert.equal(profileFromText("not a profile"), null);
  assert.equal(profileFromText("[1]"), null);
  assert.equal(profileFromText("null"), null);
  assert.equal(profileFromText(null), null);
  assert.deepEqual(profileFromText('{"interviewer":"Dana","title":"kept by nobody"}'), { interviewer: "Dana" });
});

test("the browser keeps one profile under one name, gives it back and forgets it when asked", () => {
  const storage = storageInMemory();
  assert.equal(keptProfile(storage), null);
  assert.equal(keepProfile(ANSWERS, storage), true);
  assert.deepEqual([...storage.entries.keys()], ["sapiens.interviewerProfile"]);
  assert.deepEqual(keptProfile(storage), PROFILE);
  assert.equal(keepProfile({ ...ANSWERS, company: "Southwind" }, storage), true);
  assert.equal(storage.entries.size, 1);
  assert.equal(keptProfile(storage).company, "Southwind");
  assert.equal(forgetProfile(storage), true);
  assert.equal(keptProfile(storage), null);
});

test("a browser that refuses storage keeps no profile and breaks nothing", () => {
  const storage = storageThatRefuses();
  assert.equal(keepProfile(ANSWERS, storage), false);
  assert.equal(keptProfile(storage), null);
  assert.equal(forgetProfile(storage), false);
});
