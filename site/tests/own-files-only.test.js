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
  "assets/repository.js": ["https://github.com/io-hexagonal/sapiens", "https://github.com/${owner}/${firstFolder}"],
  "assets/invitation.js": ["sapiens://invite/"],
};

const WAYS_TO_SEND = ["fetch", "XMLHttpRequest", "sendBeacon", "WebSocket", "EventSource", "RTCPeerConnection", "serviceWorker"];
const LOCAL_STORAGE = "localStorage";
const WAYS_TO_STORE = [LOCAL_STORAGE, "sessionStorage", "indexedDB", "cookie", "caches"];
const MODULE_THAT_KEEPS_THE_READING_KEY = "assets/kept-keys.js";
const MODULE_THAT_KEEPS_THE_INTERVIEWERS_PROFILE = "assets/kept-profile.js";
const NAME_OF_THE_ENTRIES_EACH_MODULE_KEEPS = {
  [MODULE_THAT_KEEPS_THE_READING_KEY]: /["'`]sapiens\.readingKey\.["'`]/,
  [MODULE_THAT_KEEPS_THE_INTERVIEWERS_PROFILE]: /["'`]sapiens\.interviewerProfile["'`]/,
};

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

test("the only addresses with a host that scripts write are the repository of the app, the repository of the site and the link that opens the app", () => {
  for (const { path, text } of publishedFilesEndingIn(".js")) {
    assert.deepEqual(text.match(ADDRESS_WITH_A_HOST) ?? [], ADDRESSES_WITH_A_HOST_THAT_SCRIPTS_MAY_WRITE[path] ?? [], path);
  }
});

test("no script sends anything", () => {
  for (const { path, text } of publishedFilesEndingIn(".js")) {
    for (const way of WAYS_TO_SEND) {
      assert.doesNotMatch(text, new RegExp(`\\b${way}\\b`), `${path} uses ${way}`);
    }
  }
});

test("no script stores anything in the browser, apart from the two modules that keep the reading key and the interviewer's profile in local storage", () => {
  for (const { path, text } of publishedFilesEndingIn(".js")) {
    const mayUseLocalStorage = Object.hasOwn(NAME_OF_THE_ENTRIES_EACH_MODULE_KEEPS, path);
    const waysItMayNotUse = mayUseLocalStorage ? WAYS_TO_STORE.filter((way) => way !== LOCAL_STORAGE) : WAYS_TO_STORE;
    for (const way of waysItMayNotUse) {
      assert.doesNotMatch(text, new RegExp(`\\b${way}\\b`), `${path} uses ${way}`);
    }
  }
});

test("each module that keeps something stores entries of one name and nothing else", () => {
  for (const [module, nameOfItsEntries] of Object.entries(NAME_OF_THE_ENTRIES_EACH_MODULE_KEEPS)) {
    const { text } = publishedFilesEndingIn(".js").find(({ path }) => path === module);
    assert.match(text, nameOfItsEntries, module);
    assert.equal(text.match(/\.setItem\(/g).length, 1, module);
    assert.doesNotMatch(text, /\.(?:clear|key)\(/, module);
    assert.match(text, /\.setItem\(nameOfEntry\(/, module);
    assert.doesNotMatch(text, /\.removeItem\((?!nameOfEntry\()/, module);
  }
});

test("only the interviewer's profile can be removed, and the reading key never is", () => {
  const { text } = publishedFilesEndingIn(".js").find(({ path }) => path === MODULE_THAT_KEEPS_THE_READING_KEY);
  assert.doesNotMatch(text, /\.removeItem\(/);
});

test("every page carries a policy that loads from the site alone, sends no form anywhere and takes no base address or plugin", () => {
  for (const { path, text } of publishedFilesEndingIn(".html")) {
    const policy = text.match(/<meta http-equiv="Content-Security-Policy" content="([^"]*)">/)?.[1] ?? "";
    assert.deepEqual(policy.split("; "), ["default-src 'self'", "img-src 'self' data:", "base-uri 'none'", "form-action 'none'", "object-src 'none'"], path);
  }
});

test("no page and no script takes a reading key from an address, where a browser's history would keep it", () => {
  for (const { path, text } of [...publishedFilesEndingIn(".html"), ...publishedFilesEndingIn(".js")]) {
    assert.doesNotMatch(text, /#key=|["'`]key=|reading link/i, path);
  }
});
