// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { keptKeyInReadingLink } from "../assets/reading-key.js";
import { addressHoldingReadingLinkFile, readingLinkFile, readingLinkFileName } from "../assets/reading-link-file.js";
import { sampleInvitation } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const { keptKey } = sharedFormatFixture("sealed-report-cases.json");
const READING_LINK = `https://sapiens.example/report/#key=${keptKey}`;

test("the file names the interview, says who may have it, and holds the reading link on a line of its own", () => {
  const lines = readingLinkFile({ invitation: sampleInvitation(), readingLink: READING_LINK }).split("\r\n");
  assert.equal(lines[0], 'Sapiens reading link for "Senior engineer interview", Northwind');
  assert.ok(lines.some((line) => /send it to nobody/.test(line)));
  assert.ok(lines.includes(READING_LINK));
});

test("the whole file, pasted where a reading link is asked for, gives the kept key", () => {
  assert.equal(keptKeyInReadingLink(readingLinkFile({ invitation: sampleInvitation(), readingLink: READING_LINK })), keptKey);
});

test("the file is named after the interview, without characters a file name cannot hold", () => {
  assert.equal(readingLinkFileName(sampleInvitation()), "Senior engineer interview, Sapiens reading link.txt");
  assert.equal(readingLinkFileName(sampleInvitation({ title: "Design/build: round 2?" })), "Design build  round 2, Sapiens reading link.txt");
});

test("the file is held whole in the address the page offers, so that nothing is fetched to save it", () => {
  const file = readingLinkFile({ invitation: sampleInvitation({ title: "Entrevista: señor & señora #1" }), readingLink: READING_LINK });
  const address = addressHoldingReadingLinkFile(file);
  assert.match(address, /^data:text\/plain;charset=utf-8,Sapiens%20reading%20link/);
  assert.equal(decodeURIComponent(address.slice(address.indexOf(",") + 1)), file);
  assert.doesNotMatch(address, /[#&\s]/);
});
