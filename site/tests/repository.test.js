// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { releasesAddressOfPagesSite } from "../assets/repository.js";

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
