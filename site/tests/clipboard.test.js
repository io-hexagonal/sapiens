// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { WORDS_OF_A_PASTED_LINK, linkAsHtml } from "../assets/clipboard.js";

test("a pasted link shows a short sentence and leads to the whole address", () => {
  assert.equal(WORDS_OF_A_PASTED_LINK, "Open your Sapiens invitation");
  assert.equal(linkAsHtml("https://example.github.io/sapiens/join/#eyJ2ZXJzaW9uIjoxfQ"), '<a href="https://example.github.io/sapiens/join/#eyJ2ZXJzaW9uIjoxfQ">Open your Sapiens invitation</a>');
});

test("every character HTML reserves is escaped in the address, so it cannot end the link early", () => {
  assert.equal(linkAsHtml(`https://example.org/join/?a=1&b="2"'<x>`), '<a href="https://example.org/join/?a=1&amp;b=&quot;2&quot;&#39;&lt;x&gt;">Open your Sapiens invitation</a>');
});

test("an escaped address is escaped again, so what is pasted is the address as written", () => {
  assert.equal(linkAsHtml("https://example.org/#&amp;"), '<a href="https://example.org/#&amp;amp;">Open your Sapiens invitation</a>');
});
