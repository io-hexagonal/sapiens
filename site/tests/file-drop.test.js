// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { carriesFiles, dropZoneInWords, fileReadInWords } from "../assets/file-drop.js";

test("a drag carries files when the browser lists files among what is dragged", () => {
  assert.equal(carriesFiles(["Files"]), true);
  assert.equal(carriesFiles(["text/plain", "Files"]), true);
});

test("a drag of text or a link carries no files", () => {
  assert.equal(carriesFiles(["text/plain", "text/uri-list"]), false);
  assert.equal(carriesFiles([]), false);
});

test("the drop zone asks for a file and offers choosing one while it waits", () => {
  const words = dropZoneInWords({ isHeldOver: false, refusedFileName: null });
  assert.equal(words.prompt, "Drop the report file here");
  assert.match(words.alternative, /\.sapiens\./);
  assert.doesNotMatch(words.alternative, /\.json/);
  assert.match(words.alternative, /choose it/);
});

test("the drop zone says what letting go does while a file is held over it", () => {
  const words = dropZoneInWords({ isHeldOver: true, refusedFileName: "notes.json" });
  assert.equal(words.prompt, "Let go to read the file");
  assert.match(words.alternative, /\.sapiens,/);
  assert.match(words.alternative, /\.sapiens\.json for a rehearsal/);
});

test("the drop zone names a file that was refused and asks for another", () => {
  const words = dropZoneInWords({ isHeldOver: false, refusedFileName: "notes.json" });
  assert.equal(words.prompt, "notes.json was not opened");
  assert.match(words.alternative, /another file/);
});

test("a file that was read is named", () => {
  assert.equal(fileReadInWords("Senior engineer interview 2026-12-04.sapiens"), "Read from Senior engineer interview 2026-12-04.sapiens.");
});

test("the drop zone never raises its voice", () => {
  const everythingItSays = [
    dropZoneInWords({ isHeldOver: false, refusedFileName: null }),
    dropZoneInWords({ isHeldOver: true, refusedFileName: null }),
    dropZoneInWords({ isHeldOver: false, refusedFileName: "notes.json" }),
  ].flatMap((words) => [words.prompt, words.alternative]);
  for (const sentence of everythingItSays) {
    assert.doesNotMatch(sentence, /!|error|invalid|failed/i);
  }
});
