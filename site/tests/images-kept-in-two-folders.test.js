// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const IMAGES_OF_THE_DOCUMENTS = new URL("../../docs/assets/", import.meta.url);
const IMAGES_OF_THE_SITE = new URL("../assets/", import.meta.url);
const IMAGES_OF_THE_APP = new URL("../../apps/macos/Sapiens/Assets.xcassets/", import.meta.url);
const IMAGES_KEPT_IN_BOTH = ["hero.png", "mark.png", "wordmark-dark.png", "wordmark.png"];
const IMAGES_THE_APP_SHARES = [
  { ofTheApp: "Mark.imageset/mark.png", ofTheDocuments: "mark.png" },
  { ofTheApp: "AppIcon.appiconset/icon_512x512@2x.png", ofTheDocuments: "app-icon.png" },
];

test("an image kept both for the documents and for the site is the same file in both folders", () => {
  const ofTheSite = readdirSync(IMAGES_OF_THE_SITE);
  const keptInBoth = readdirSync(IMAGES_OF_THE_DOCUMENTS).filter((name) => ofTheSite.includes(name));
  assert.deepEqual(keptInBoth.sort(), IMAGES_KEPT_IN_BOTH);
  for (const name of keptInBoth) {
    assert.ok(readFileSync(new URL(name, IMAGES_OF_THE_DOCUMENTS)).equals(readFileSync(new URL(name, IMAGES_OF_THE_SITE))), name);
  }
});

test("the mark and the icon the documents show are the app's own", () => {
  for (const { ofTheApp, ofTheDocuments } of IMAGES_THE_APP_SHARES) {
    assert.ok(readFileSync(new URL(ofTheApp, IMAGES_OF_THE_APP)).equals(readFileSync(new URL(ofTheDocuments, IMAGES_OF_THE_DOCUMENTS))), ofTheApp);
  }
});
