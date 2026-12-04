// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { wordsNeverSaidIn } from "./words-never-said.js";

const SITE = new URL("../", import.meta.url);
const SHARED_WORDING = new URL("../core/fixtures/wording/", SITE);
const THE_LISTS_OF_WORDS_NEVER_SAID = ["words-never-said.json", "words-never-said-of-devices.json"];

function filesOfTheSite() {
  return readdirSync(SITE, { recursive: true })
    .filter((path) => !path.startsWith("tests") && !path.startsWith("node_modules") && /\.(html|js)$/.test(path));
}

function everyStringIn(value) {
  if (typeof value === "string") return [value];
  if (value === null || typeof value !== "object") return [];
  return Object.values(value).flatMap(everyStringIn);
}

test("no page or script of the site says a word Sapiens never says", () => {
  const files = filesOfTheSite();
  assert.ok(files.includes("index.html") && files.some((path) => path.endsWith("join-page.js")));
  for (const path of files) {
    assert.deepEqual(wordsNeverSaidIn(readFileSync(new URL(path, SITE), "utf8")), [], path);
  }
});

test("no sentence the core, the app and the Windows host share says a word Sapiens never says", () => {
  const fixtures = readdirSync(SHARED_WORDING).filter((name) => name.endsWith(".json") && !THE_LISTS_OF_WORDS_NEVER_SAID.includes(name));
  assert.ok(fixtures.includes("evidence.json") && fixtures.includes("report-sending.json"));
  for (const name of fixtures) {
    for (const sentence of everyStringIn(JSON.parse(readFileSync(new URL(name, SHARED_WORDING), "utf8")))) {
      assert.deepEqual(wordsNeverSaidIn(sentence), [], `${name}: ${sentence}`);
    }
  }
});
