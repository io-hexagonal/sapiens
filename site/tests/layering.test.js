// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { publishedFilesEndingIn } from "./site-files.js";

const MODULES_THAT_TOUCH_THE_PAGE = [
  "assets/clipboard.js",
  "assets/date-picker.js",
  "assets/dom.js",
  "assets/evidence-view.js",
  "assets/home-page.js",
  "assets/invite-page.js",
  "assets/join-page.js",
  "assets/logo-field.js",
  "assets/report-asks.js",
  "assets/report-page.js",
  "assets/report-view.js",
  "assets/time-field.js",
];

const USE_OF_THE_BROWSER_PAGE = /\b(?:document|window|location|navigator|history)\s*\./;
const MODULE_IMPORTED = /^import\b[^;"]*"\.\/([^"]+)"/gm;

function modulesImportedBy(text) {
  return Array.from(text.matchAll(MODULE_IMPORTED), (match) => `assets/${match[1]}`);
}

const scripts = publishedFilesEndingIn(".js");
const scriptsThatMustNotTouchThePage = scripts.filter(({ path }) => !MODULES_THAT_TOUCH_THE_PAGE.includes(path));

test("every module named as touching the page exists", () => {
  const paths = scripts.map(({ path }) => path);
  for (const module of MODULES_THAT_TOUCH_THE_PAGE) {
    assert.ok(paths.includes(module), module);
  }
});

test("a module of format, wording or helpers does not use the browser's page", () => {
  for (const { path, text } of scriptsThatMustNotTouchThePage) {
    assert.doesNotMatch(text, USE_OF_THE_BROWSER_PAGE, path);
  }
});

test("a module of format, wording or helpers imports no module that touches the page", () => {
  for (const { path, text } of scriptsThatMustNotTouchThePage) {
    const touching = modulesImportedBy(text).filter((module) => MODULES_THAT_TOUCH_THE_PAGE.includes(module));
    assert.deepEqual(touching, [], path);
  }
});

test("the page that makes an invitation loads nothing that reads a report", () => {
  const textOf = new Map(scripts.map(({ path, text }) => [path, text]));
  const loaded = new Set(["assets/invite-page.js"]);
  for (const module of loaded) {
    for (const imported of modulesImportedBy(textOf.get(module))) {
      loaded.add(imported);
    }
  }
  assert.ok(loaded.has("assets/reading-key-file.js"));
  for (const module of ["assets/report.js", "assets/sealed-report.js", "assets/report-bytes.js", "assets/app-icon.js"]) {
    assert.ok(!loaded.has(module), module);
  }
});
