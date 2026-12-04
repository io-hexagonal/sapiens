// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { LISTED_AI_TOOLS, listedAiTool, nameAsShown } from "../assets/listed-ai-tools.js";
import { markOfService } from "../assets/service-marks.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const TABLE_OF_THE_CORE = readFileSync(new URL("../../core/crates/sapiens-domain/src/listed/ai_tools.rs", import.meta.url), "utf8").match(
  /const NORMALIZED_NAMES_OF_AI_TOOLS_AND_THE_SERVICE_OF_EACH: &\[\(&str, &str\)\] = &\[(.*?)\];/s,
);
const SERVICE_OF_EACH_TOOL_IN_THE_CORE = new Map(Array.from((TABLE_OF_THE_CORE?.[1] ?? "").matchAll(/\("([^"]+)", "([^"]+)"\)/g), ([, name, service]) => [name, service]));

test("every AI tool the site lists is one the core lists by that name, with the service the core gives it", () => {
  assert.ok(SERVICE_OF_EACH_TOOL_IN_THE_CORE.size > 0, "listed/ai_tools.rs no longer holds its table of AI tools as this test reads it");
  assert.ok(Object.keys(LISTED_AI_TOOLS).length > 0);
  for (const [name, { service }] of Object.entries(LISTED_AI_TOOLS)) {
    assert.equal(SERVICE_OF_EACH_TOOL_IN_THE_CORE.get(name), service, name);
  }
});

test("a listed AI tool is shown by the name of its product, and every other by the name the report gives", () => {
  assert.equal(nameAsShown("claude"), "Claude");
  assert.equal(nameAsShown("Editor"), "Editor");
  assert.equal(nameAsShown("Claude Helper"), "Claude Helper");
  assert.equal(nameAsShown("toString"), "toString");
});

test("a listed AI tool names a service the core lists, which has a mark", () => {
  const { service } = listedAiTool("claude");
  assert.ok(sharedFormatFixture("listed-ai-services.json").includes(service));
  assert.notEqual(markOfService(service).file, null);
  assert.equal(listedAiTool("Editor"), null);
});
