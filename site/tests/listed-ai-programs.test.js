// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { listedAiProgram, nameAsShown } from "../assets/listed-ai-programs.js";
import { markOfService } from "../assets/service-marks.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

test("a listed program is shown by the name of its product, and every other by the name the report gives", () => {
  assert.equal(nameAsShown("claude"), "Claude");
  assert.equal(nameAsShown("Editor"), "Editor");
  assert.equal(nameAsShown("Claude Helper"), "Claude Helper");
  assert.equal(nameAsShown("toString"), "toString");
});

test("a listed program names a service the core lists, which has a mark", () => {
  const { service } = listedAiProgram("claude");
  assert.ok(sharedFormatFixture("listed-ai-services.json").includes(service));
  assert.notEqual(markOfService(service).file, null);
  assert.equal(listedAiProgram("Editor"), null);
});
