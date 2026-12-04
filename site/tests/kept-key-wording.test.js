// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  KEY_KEPT_IN_PLACE_OF_ANOTHER,
  KEY_NOT_KEPT_IN_PLACE_OF_ANOTHER,
  NOT_A_READING_KEY,
  keyGivenInWords,
  whereTheKeyIsKeptInWords,
  whetherTheKeyIsSavedInWords,
} from "../assets/kept-key-wording.js";
import { KEEPING } from "../assets/kept-keys.js";
import { wordsNeverSaidIn } from "./words-never-said.js";

const EVERYTHING_SAID_ABOUT_A_KEPT_KEY = [
  NOT_A_READING_KEY,
  KEY_KEPT_IN_PLACE_OF_ANOTHER,
  KEY_NOT_KEPT_IN_PLACE_OF_ANOTHER,
  whereTheKeyIsKeptInWords(true),
  whereTheKeyIsKeptInWords(false),
  ...[true, false].flatMap((isSaved) => [true, false].map((isKeptInThisBrowser) => whetherTheKeyIsSavedInWords({ isSaved, isKeptInThisBrowser }))),
  ...Object.values(KEEPING).map(keyGivenInWords),
];

test("the interviewer is told first what losing the key costs: that nobody can then read the report", () => {
  const words = whereTheKeyIsKeptInWords(true);
  assert.match(words, /^Only this key opens the report\./);
  assert.match(words, /This browser keeps it, so the report opens here/);
  assert.match(words, /If this browser's data is cleared and you have not saved the key, nobody can read the report/);
  assert.match(words, /send it to nobody/);
});

test("the interviewer is told when the browser did not keep the key, and that the saved copy is then the only way", () => {
  const words = whereTheKeyIsKeptInWords(false);
  assert.match(words, /could not keep it/);
  assert.match(words, /the only thing that opens the report/);
  assert.match(words, /send it to nobody/);
  assert.doesNotMatch(words, /This browser keeps it/);
});

test("until the key is saved the page says so, and what closing would lose", () => {
  assert.equal(whetherTheKeyIsSavedInWords({ isSaved: false, isKeptInThisBrowser: true }), "Not saved yet. Closing this loses the only copy outside this browser.");
  assert.equal(whetherTheKeyIsSavedInWords({ isSaved: false, isKeptInThisBrowser: false }), "Not saved yet. Closing this loses the only copy there is.");
  assert.match(whetherTheKeyIsSavedInWords({ isSaved: true, isKeptInThisBrowser: true }), /^Saved\./);
});

test("a key that was given says which of three things happened to it, and each says only what the page then does", () => {
  assert.match(keyGivenInWords(KEEPING.kept), /now keeps the reading key you gave/);
  assert.match(keyGivenInWords(KEEPING.refused), /could not keep the reading key\. It is held until this page is closed/);
  assert.match(keyGivenInWords(KEEPING.anotherKeyIsKept), /keeps a different reading key for that invitation\. The one you just gave is used on this page as well/);
  assert.doesNotMatch(keyGivenInWords(KEEPING.refused), /different reading key/);
  assert.doesNotMatch(keyGivenInWords(KEEPING.anotherKeyIsKept), /could not keep/);
});

test("nothing said about a kept key raises its voice or uses a word the product does not", () => {
  for (const sentence of EVERYTHING_SAID_ABOUT_A_KEPT_KEY) {
    assert.match(sentence, /\.$/);
    assert.deepEqual(wordsNeverSaidIn(sentence), [], sentence);
    assert.doesNotMatch(sentence, /!|error|invalid|failed|reading link/i);
  }
});
