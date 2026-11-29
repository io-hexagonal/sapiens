// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { READ_FROM_THE_ADDRESS, carriesFiles, dropZoneInWords, fileReadInWords } from "../assets/file-drop.js";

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
  assert.equal(words.choose, "Choose a report");
});

test("while a report waits for its key, the drop zone asks for the reading key file and says the report is waiting", () => {
  const words = dropZoneInWords({ isHeldOver: false, refusedFileName: "Senior engineer interview 2026-12-04.sapiens", isAReportWaitingForItsKey: true });
  assert.equal(words.prompt, "Drop your reading key file here");
  assert.match(words.alternative, /The report is waiting, and opens as soon as its key is given/);
  assert.doesNotMatch(words.prompt, /was not opened/);
});

test("a report read from the address says so in the reader's words, and how to read it again once the page has taken it out", () => {
  assert.equal(READ_FROM_THE_ADDRESS, "Read from the link you opened. To read it again, open that link again.");
});

test("the drop zone says what letting go does while a file is held over it", () => {
  const words = dropZoneInWords({ isHeldOver: true, refusedFileName: "notes.json" });
  assert.equal(words.prompt, "Let go to read the file");
  assert.match(words.alternative, /\.sapiens,/);
  assert.match(words.alternative, /\.sapiens\.json for a rehearsal/);
  assert.match(words.alternative, /reading key is the text file you saved/);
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
    dropZoneInWords({ isHeldOver: false, refusedFileName: null, isAReportWaitingForItsKey: true }),
  ].flatMap((words) => [words.prompt, words.alternative, words.choose]);
  for (const sentence of everythingItSays) {
    assert.doesNotMatch(sentence, /!|error|invalid|failed/i);
  }
});
