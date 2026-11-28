// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";
import { FOLDERS_OF_THIS_SITE, releasesAddressOfPagesSite } from "../assets/repository.js";

const SITE = new URL("../", import.meta.url);
const FOLDERS_THAT_ARE_NOT_PUBLISHED = ["tests"];

test("a project site on GitHub Pages leads to the releases of its own repository", () => {
  assert.equal(
    releasesAddressOfPagesSite({ hostname: "example.github.io", pathname: "/sapiens/join/" }),
    "https://github.com/example/sapiens/releases",
  );
});

test("a site whose repository cannot be told from its address gives no releases address", () => {
  assert.equal(releasesAddressOfPagesSite({ hostname: "example.github.io", pathname: "/join/" }), null);
  assert.equal(releasesAddressOfPagesSite({ hostname: "example.github.io", pathname: "/" }), null);
  assert.equal(releasesAddressOfPagesSite({ hostname: "sapiens.example.org", pathname: "/sapiens/join/" }), null);
  assert.equal(releasesAddressOfPagesSite({ hostname: "localhost", pathname: "/join/index.html" }), null);
});

test("a folder of the site is never taken for the name of a repository", () => {
  for (const folder of FOLDERS_OF_THIS_SITE) {
    assert.equal(releasesAddressOfPagesSite({ hostname: "example.github.io", pathname: `/${folder}/` }), null, folder);
  }
});

test("the folders of the site are exactly the folders that are published", () => {
  const foldersInTheSite = readdirSync(SITE, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && !FOLDERS_THAT_ARE_NOT_PUBLISHED.includes(entry.name))
    .map((entry) => entry.name);
  assert.deepEqual(foldersInTheSite.sort(), [...FOLDERS_OF_THIS_SITE].sort());
});
