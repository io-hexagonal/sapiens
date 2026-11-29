// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { monogramOf } from "../assets/monogram.js";

test("a monogram is the first letter or digit of a name, in capitals", () => {
  assert.equal(monogramOf("claude"), "C");
  assert.equal(monogramOf("Web content (Safari / WebKit)"), "W");
  assert.equal(monogramOf("  ébauche"), "É");
  assert.equal(monogramOf("1Password"), "1");
  assert.equal(monogramOf("(helper)"), "H");
});

test("a name with no letter or digit has a question mark for its monogram", () => {
  assert.equal(monogramOf(""), "?");
  assert.equal(monogramOf("--"), "?");
});
