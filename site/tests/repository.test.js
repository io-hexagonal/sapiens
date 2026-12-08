// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";
import { FOLDERS_OF_THIS_SITE, NAME_OF_THE_APP_IN_A_RELEASE, REPOSITORY_OF_THE_APP, downloadAddressOfTheApp, repositoryAddressOfPagesSite, repositoryOfTheAppFor } from "../assets/repository.js";

const SITE = new URL("../", import.meta.url);
const FOLDERS_THAT_ARE_NOT_PUBLISHED = ["tests"];

test("a project site on GitHub Pages leads to the app in the latest release of its own repository", () => {
  assert.equal(
    downloadAddressOfTheApp({ hostname: "example.github.io", pathname: "/sapiens/join/" }),
    `https://github.com/example/sapiens/releases/latest/download/${NAME_OF_THE_APP_IN_A_RELEASE}`,
  );
});

test("a project site on GitHub Pages names its own repository, and any other site names none", () => {
  assert.equal(repositoryAddressOfPagesSite({ hostname: "example.github.io", pathname: "/sapiens/report/" }), "https://github.com/example/sapiens");
  assert.equal(repositoryAddressOfPagesSite({ hostname: "localhost", pathname: "/report/" }), null);
});

test("a site whose repository cannot be told from its address leads to the app in the latest release of the app's own repository", () => {
  const latestReleaseOfTheApp = `${REPOSITORY_OF_THE_APP}/releases/latest/download/${NAME_OF_THE_APP_IN_A_RELEASE}`;
  assert.equal(downloadAddressOfTheApp({ hostname: "example.github.io", pathname: "/join/" }), latestReleaseOfTheApp);
  assert.equal(downloadAddressOfTheApp({ hostname: "example.github.io", pathname: "/" }), latestReleaseOfTheApp);
  assert.equal(downloadAddressOfTheApp({ hostname: "sapiens.hexagonal.io", pathname: "/join/" }), latestReleaseOfTheApp);
  assert.equal(downloadAddressOfTheApp({ hostname: "localhost", pathname: "/join/index.html" }), latestReleaseOfTheApp);
});

test("the star is asked for the repository of a project site on GitHub Pages, and anywhere else for the app's own", () => {
  assert.equal(repositoryOfTheAppFor({ hostname: "example.github.io", pathname: "/sapiens/report/" }), "https://github.com/example/sapiens");
  assert.equal(repositoryOfTheAppFor({ hostname: "sapiens.hexagonal.io", pathname: "/report/" }), REPOSITORY_OF_THE_APP);
  assert.equal(repositoryOfTheAppFor({ hostname: "localhost", pathname: "/report/index.html" }), REPOSITORY_OF_THE_APP);
  assert.equal(REPOSITORY_OF_THE_APP, "https://github.com/io-hexagonal/sapiens");
});

test("a folder of the site is never taken for the name of a repository", () => {
  for (const folder of FOLDERS_OF_THIS_SITE) {
    assert.equal(repositoryAddressOfPagesSite({ hostname: "example.github.io", pathname: `/${folder}/` }), null, folder);
  }
});

test("the folders of the site are exactly the folders that are published", () => {
  const foldersInTheSite = readdirSync(SITE, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && !FOLDERS_THAT_ARE_NOT_PUBLISHED.includes(entry.name))
    .map((entry) => entry.name);
  assert.deepEqual(foldersInTheSite.sort(), [...FOLDERS_OF_THIS_SITE].sort());
});
