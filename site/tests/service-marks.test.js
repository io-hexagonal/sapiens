// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { lstatSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { FOLDER_OF_THE_MARKS, MARK_FILE_OF_SERVICE, markOfService, servicesInWords } from "../assets/service-marks.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const FOLDER = new URL(`../assets/${FOLDER_OF_THE_MARKS}/`, import.meta.url);
const ASSET_CATALOG_FOLDER = new URL("../../apps/macos/Sapiens/Assets.xcassets/ServiceMarks/", import.meta.url);
const HOME_PAGE = new URL("../index.html", import.meta.url);
const NOTICE = "NOTICE.md";
const IMAGE_SET = ".imageset";

const TEN_PROVIDERS_A_CANDIDATE_MOST_LIKELY_USES = [
  ["OpenAI"],
  ["Anthropic"],
  ["Google Gemini"],
  ["Microsoft Copilot", "Azure OpenAI"],
  ["GitHub Copilot"],
  ["Mistral"],
  ["DeepSeek"],
  ["Perplexity"],
  ["Deepgram"],
  ["Hugging Face"],
];

const SHOWN_WITH_THE_PLAIN_MARK_BECAUSE_THEIR_OWNERS_REQUIRE_A_LICENCE = ["Anthropic", "Google Gemini", "Microsoft Copilot", "Azure OpenAI"];

const listedServices = sharedFormatFixture("listed-ai-services.json");
const servicesWithAMark = Object.keys(MARK_FILE_OF_SERVICE);

test("every service with a mark is a service the core lists", () => {
  assert.deepEqual(servicesWithAMark.filter((name) => !listedServices.includes(name)), []);
});

test("each of the ten providers has its mark, unless its owner requires a licence for it", () => {
  assert.equal(TEN_PROVIDERS_A_CANDIDATE_MOST_LIKELY_USES.length, 10);
  for (const name of TEN_PROVIDERS_A_CANDIDATE_MOST_LIKELY_USES.flat()) {
    assert.ok(listedServices.includes(name), `${name} is listed by the core`);
    const isWithheld = SHOWN_WITH_THE_PLAIN_MARK_BECAUSE_THEIR_OWNERS_REQUIRE_A_LICENCE.includes(name);
    assert.equal(servicesWithAMark.includes(name), !isWithheld, name);
  }
});

test("only the ten providers have a mark", () => {
  const ten = TEN_PROVIDERS_A_CANDIDATE_MOST_LIKELY_USES.flat();
  assert.deepEqual(servicesWithAMark.filter((name) => !ten.includes(name)), []);
});

test("every mark is an SVG file in the folder that refers to nothing outside itself", () => {
  for (const file of Object.values(MARK_FILE_OF_SERVICE)) {
    const svg = readFileSync(new URL(file, FOLDER), "utf8");
    assert.match(svg, /^(?:<\?xml[^>]*>\s*)?<svg\b/, file);
    assert.doesNotMatch(svg, /<script|<image|<foreignObject|\bhref="(?!#)/i, file);
  }
});

test("every file in the folder is a mark in use, apart from the notice of where they came from", () => {
  const files = readdirSync(FOLDER).filter((file) => file !== NOTICE).sort();
  assert.deepEqual(files, Object.values(MARK_FILE_OF_SERVICE).sort());
});

test("the notice names every mark", () => {
  const notice = readFileSync(new URL(NOTICE, FOLDER), "utf8");
  for (const [name, file] of Object.entries(MARK_FILE_OF_SERVICE)) {
    assert.ok(notice.includes(`| ${name} | \`${file}\` |`), name);
  }
});

test("the app's asset catalog holds each mark under its service's name, as a link to the same file", () => {
  const imageSets = readdirSync(ASSET_CATALOG_FOLDER).filter((entry) => entry.endsWith(IMAGE_SET));
  assert.deepEqual(imageSets.map((entry) => entry.slice(0, -IMAGE_SET.length)).sort(), [...servicesWithAMark].sort());
  for (const [name, file] of Object.entries(MARK_FILE_OF_SERVICE)) {
    const imageInTheCatalog = new URL(`${encodeURIComponent(name)}${IMAGE_SET}/${file}`, ASSET_CATALOG_FOLDER);
    assert.ok(lstatSync(imageInTheCatalog).isSymbolicLink(), `${name} is a link, not a copy`);
    assert.equal(realpathSync(imageInTheCatalog), realpathSync(fileURLToPath(new URL(file, FOLDER))), name);
  }
});

test("a service with a mark is shown by its file, and every other by a plain mark of its first letter", () => {
  assert.deepEqual(markOfService("OpenAI"), { name: "OpenAI", file: "service-marks/openai.svg", monogram: "O" });
  assert.deepEqual(markOfService("Rev AI"), { name: "Rev AI", file: null, monogram: "R" });
  assert.equal(markOfService("xAI").monogram, "X");
  assert.equal(markOfService("Anthropic").file, null);
  assert.equal(markOfService("").monogram, "?");
});

test("the services of a line are said in the order the line names them", () => {
  assert.equal(servicesInWords(["OpenAI", "Deepgram"]), "OpenAI, Deepgram");
});

test("the sample report on the home page shows marks that exist, each named", () => {
  const page = readFileSync(HOME_PAGE, "utf8");
  const marks = Array.from(page.matchAll(/<img class="service-mark" src="assets\/service-marks\/([a-z-]+\.svg)" alt="" title="([^"]+)"/g));
  assert.ok(marks.length > 0);
  for (const [, file, name] of marks) {
    assert.equal(MARK_FILE_OF_SERVICE[name], file, name);
  }
});
