// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { base64urlToBytes } from "../assets/base64url.js";
import { keptKeyInText } from "../assets/reading-key.js";
import { addressHoldingReadingKeyFile, keptKeyInFile, readingKeyFile, readingKeyFileName } from "../assets/reading-key-file.js";
import { sampleInvitation } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const { keptKey, sealed } = sharedFormatFixture("sealed-report-cases.json");
const BYTES_OF_THE_REPORT_AS_SPECIFIED = new Uint8Array(readFileSync(new URL("../../core/fixtures/formats/report.json", import.meta.url)));

function bytesOf(text) {
  return new TextEncoder().encode(text);
}

test("the file names the interview, says how to use it and who may have it, and holds the kept key on a line of its own", () => {
  const lines = readingKeyFile({ invitation: sampleInvitation(), keptKey }).split("\r\n");
  assert.equal(lines[0], 'Sapiens reading key for "Senior engineer interview", Northwind');
  assert.ok(lines.some((line) => /drop this file on the Read a report page/.test(line)));
  assert.ok(lines.some((line) => /send it to nobody/.test(line)));
  assert.ok(lines.includes(keptKey));
});

test("the file holds no address, so the key is never opened as a link and never lands in a browser's history", () => {
  assert.doesNotMatch(readingKeyFile({ invitation: sampleInvitation(), keptKey }), /https?:|#key=/);
});

test("the file the invitation page offers gives its kept key back when it is dropped or chosen on the report page", () => {
  const file = readingKeyFile({ invitation: sampleInvitation({ title: "Entrevista: señor & señora #1" }), keptKey });
  assert.equal(keptKeyInFile(bytesOf(file)), keptKey);
});

test("the whole file, pasted where a reading key is asked for, gives the kept key", () => {
  assert.equal(keptKeyInText(readingKeyFile({ invitation: sampleInvitation(), keptKey })), keptKey);
});

test("a report, sealed or plain, is never taken for a reading key file", () => {
  assert.equal(keptKeyInFile(base64urlToBytes(sealed)), null);
  assert.equal(keptKeyInFile(BYTES_OF_THE_REPORT_AS_SPECIFIED), null);
  assert.equal(keptKeyInFile(bytesOf("SAPIENS " + keptKey)), null);
  assert.equal(keptKeyInFile(Uint8Array.of(0xff, 0xfe)), null);
  assert.equal(keptKeyInFile(bytesOf(`${keptKey}\n${"x".repeat(8192)}`)), null);
});

test("the file is named after the interview, without characters a file name cannot hold", () => {
  assert.equal(readingKeyFileName(sampleInvitation()), "Senior engineer interview, Sapiens reading key.txt");
  assert.equal(readingKeyFileName(sampleInvitation({ title: "Design/build: round 2?" })), "Design build  round 2, Sapiens reading key.txt");
});

test("the file is held whole in the address the page offers, so that nothing is fetched to save it", () => {
  const file = readingKeyFile({ invitation: sampleInvitation({ title: "Entrevista: señor & señora #1" }), keptKey });
  const address = addressHoldingReadingKeyFile(file);
  assert.match(address, /^data:text\/plain;charset=utf-8,Sapiens%20reading%20key/);
  assert.equal(decodeURIComponent(address.slice(address.indexOf(",") + 1)), file);
  assert.doesNotMatch(address, /[#&\s]/);
});
