// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { NOT_A_READING_LINK, keyTakenFromAReadingLinkInWords, whereTheKeyIsKeptInWords } from "../assets/kept-key-wording.js";

const EVERYTHING_SAID_ABOUT_A_KEPT_KEY = [
  NOT_A_READING_LINK,
  whereTheKeyIsKeptInWords(true),
  whereTheKeyIsKeptInWords(false),
  keyTakenFromAReadingLinkInWords({ isWhole: true, isKeptInThisBrowser: true }),
  keyTakenFromAReadingLinkInWords({ isWhole: true, isKeptInThisBrowser: false }),
  keyTakenFromAReadingLinkInWords({ isWhole: false, isKeptInThisBrowser: false }),
];

test("the interviewer is told the key is kept in this browser, sent nowhere, and lost when the browser is cleared", () => {
  const words = whereTheKeyIsKeptInWords(true);
  assert.match(words, /This browser now keeps that key and sends it nowhere/);
  assert.match(words, /Clearing this browser's data removes the key/);
  assert.match(words, /save this reading link as a backup/);
  assert.match(words, /send it to nobody/);
});

test("the interviewer is told when the browser did not keep the key, and that the reading link is then the only way", () => {
  const words = whereTheKeyIsKeptInWords(false);
  assert.match(words, /could not keep the key/);
  assert.match(words, /the only thing that opens the report/);
  assert.match(words, /send it to nobody/);
  assert.doesNotMatch(words, /now keeps/);
});

test("a reading link that was opened says whether its key is now kept, held for now, or was not whole", () => {
  assert.match(keyTakenFromAReadingLinkInWords({ isWhole: true, isKeptInThisBrowser: true }), /now keeps the reading key/);
  assert.match(keyTakenFromAReadingLinkInWords({ isWhole: true, isKeptInThisBrowser: false }), /held until this page is closed/);
  assert.match(keyTakenFromAReadingLinkInWords({ isWhole: false, isKeptInThisBrowser: false }), /not whole/);
});

test("nothing said about a kept key raises its voice or uses a word the product does not", () => {
  for (const sentence of EVERYTHING_SAID_ABOUT_A_KEPT_KEY) {
    assert.match(sentence, /\.$/);
    assert.doesNotMatch(sentence, /!|error|invalid|failed|suspicious|cheat|verified|warning/i);
  }
});
