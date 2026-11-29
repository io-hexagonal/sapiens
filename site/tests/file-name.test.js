// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { titleAsFileName } from "../assets/file-name.js";

test("a title is kept as it is when a file name can hold it", () => {
  assert.equal(titleAsFileName("Senior engineer interview"), "Senior engineer interview");
});

test("a character a file name cannot hold becomes a space", () => {
  assert.equal(titleAsFileName("Design/build: round 2?"), "Design build  round 2");
});

test("a title with nothing a file name can hold is called Interview", () => {
  assert.equal(titleAsFileName("///"), "Interview");
});
