// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { publishedFilesEndingIn } from "./site-files.js";

const ADDRESS_A_PAGE_LOADS_OR_LINKS_TO = /\s(?:src|href|action|poster|srcset)="([^"]*)"/g;
const ADDRESS_A_STYLESHEET_LOADS = /url\(\s*["']?([^"')]*)["']?\s*\)|@import\s+["']([^"']*)["']/g;
const MODULE_A_SCRIPT_IMPORTS = /^import\s+(?:[\w*${},\s]+\s+from\s+)?["']([^"']*)["']|^export\s+(?:\*|\{[^}]*\})[\w\s]*from\s+["']([^"']*)["']|\bimport\s*\(\s*["'`]([^"'`]*)["'`]/gm;
const ADDRESS_WITH_A_HOST = /[a-z][a-z0-9+.-]*:\/\/[^\s"'`)]*/gi;
const STARTS_WITH_A_SCHEME_OR_A_HOST = /^(?:[a-z][a-z0-9+.-]*:|\/\/)/i;
const IMAGE_HELD_IN_THE_STYLESHEET_ITSELF = /^data:image\//;
const MAIL_DRAFT_THE_READER_OPENS = "mailto:";

const ADDRESSES_WITH_A_HOST_THAT_SCRIPTS_MAY_WRITE = {
  "assets/repository.js": ["https://github.com/${owner}/${firstFolder}/releases/latest/download/Sapiens.zip"],
  "assets/invitation.js": ["sapiens://invite/"],
};

const WAYS_TO_SEND_OR_STORE = [
  "fetch",
  "XMLHttpRequest",
  "sendBeacon",
  "WebSocket",
  "EventSource",
  "RTCPeerConnection",
  "localStorage",
  "sessionStorage",
  "indexedDB",
  "cookie",
  "caches",
  "serviceWorker",
];

function allMatches(text, pattern) {
  return Array.from(text.matchAll(pattern), (match) => match.slice(1).find((group) => group !== undefined));
}

test("the site has pages, scripts and a stylesheet to look at", () => {
  assert.ok(publishedFilesEndingIn(".html").length >= 5);
  assert.ok(publishedFilesEndingIn(".js").length >= 20);
  assert.equal(publishedFilesEndingIn(".css").length, 1);
});

test("a page loads and links to files of this site only, apart from opening a mail draft", () => {
  for (const { path, text } of publishedFilesEndingIn(".html")) {
    for (const address of allMatches(text, ADDRESS_A_PAGE_LOADS_OR_LINKS_TO)) {
      const isOwnFile = !STARTS_WITH_A_SCHEME_OR_A_HOST.test(address);
      assert.ok(isOwnFile || address === MAIL_DRAFT_THE_READER_OPENS, `${path} names ${address}`);
    }
  }
});

test("a page writes no address with a host", () => {
  for (const { path, text } of publishedFilesEndingIn(".html")) {
    assert.deepEqual(text.match(ADDRESS_WITH_A_HOST) ?? [], [], path);
  }
});

test("the stylesheet loads files of this site only, or images written inside it", () => {
  for (const { path, text } of publishedFilesEndingIn(".css")) {
    for (const address of allMatches(text, ADDRESS_A_STYLESHEET_LOADS)) {
      const isOwnFile = !STARTS_WITH_A_SCHEME_OR_A_HOST.test(address);
      assert.ok(isOwnFile || IMAGE_HELD_IN_THE_STYLESHEET_ITSELF.test(address), `${path} loads ${address}`);
    }
  }
});

test("a script imports modules of this site only", () => {
  for (const { path, text } of publishedFilesEndingIn(".js")) {
    for (const module of allMatches(text, MODULE_A_SCRIPT_IMPORTS)) {
      assert.match(module, /^\.\/[a-z0-9-]+\.js$/, `${path} imports ${module}`);
    }
  }
});

test("the only addresses with a host that scripts write are the latest download of the app and the link that opens it", () => {
  for (const { path, text } of publishedFilesEndingIn(".js")) {
    assert.deepEqual(text.match(ADDRESS_WITH_A_HOST) ?? [], ADDRESSES_WITH_A_HOST_THAT_SCRIPTS_MAY_WRITE[path] ?? [], path);
  }
});

test("no script sends anything or stores anything in the browser", () => {
  for (const { path, text } of publishedFilesEndingIn(".js")) {
    for (const way of WAYS_TO_SEND_OR_STORE) {
      assert.doesNotMatch(text, new RegExp(`\\b${way}\\b`), `${path} uses ${way}`);
    }
  }
});
