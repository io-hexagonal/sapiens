// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { base64urlToBytes, base64urlToText, bytesToBase64url, textToBase64url } from "../assets/base64url.js";

test("bytes are written with the URL alphabet and no padding", () => {
  assert.equal(bytesToBase64url(Uint8Array.of(0xfb, 0xff)), "-_8");
  assert.equal(bytesToBase64url(Uint8Array.of(0)), "AA");
  assert.equal(bytesToBase64url(new Uint8Array(0)), "");
});

test("every byte value comes back unchanged", () => {
  const everyByte = Uint8Array.from({ length: 256 }, (_, index) => index);
  assert.deepEqual(base64urlToBytes(bytesToBase64url(everyByte)), everyByte);
});

test("text with characters outside ASCII comes back unchanged", () => {
  const text = "Zoë Åström, 東京, 🙂";
  assert.equal(base64urlToText(textToBase64url(text)), text);
});

test("padding, the standard alphabet and stray characters are refused", () => {
  assert.equal(base64urlToBytes("AA=="), null);
  assert.equal(base64urlToBytes("+/8"), null);
  assert.equal(base64urlToBytes("A A"), null);
});

test("a length no bytes could produce is refused", () => {
  assert.equal(base64urlToBytes("AAAAA"), null);
});

test("unused trailing bits that are not zero are refused", () => {
  assert.equal(base64urlToBytes("AB"), null);
});

test("bytes that are not UTF-8 are refused as text", () => {
  assert.equal(base64urlToText(bytesToBase64url(Uint8Array.of(0xff, 0xfe))), null);
});

test("something that is not a string is refused", () => {
  assert.equal(base64urlToBytes(undefined), null);
});
