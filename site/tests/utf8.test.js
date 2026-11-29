// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { textOfUtf8 } from "../assets/utf8.js";

test("bytes of UTF-8 are read as their text", () => {
  assert.equal(textOfUtf8(new TextEncoder().encode("Zoë 東京")), "Zoë 東京");
  assert.equal(textOfUtf8(new Uint8Array(0)), "");
});

test("bytes that are not UTF-8, and no bytes, are no text", () => {
  assert.equal(textOfUtf8(Uint8Array.of(0xff, 0xfe)), null);
  assert.equal(textOfUtf8(Uint8Array.of(0xc3)), null);
  assert.equal(textOfUtf8(null), null);
});
