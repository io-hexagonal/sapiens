// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { addressHoldingCalendarFile, calendarFile, calendarFileName } from "../assets/calendar.js";
import { sampleInvitation } from "./samples.js";

const LINK = "https://example.org/join/#PAYLOAD";
const CREATED_AT = new Date("2026-11-28T09:30:00Z");

function fileFor(invitation, description = `Open this link: ${LINK}`) {
  return calendarFile({ invitation, link: LINK, description, createdAt: CREATED_AT });
}

function unfoldedLines(file) {
  return file.replaceAll("\r\n ", "").split("\r\n");
}

test("the calendar file holds one event for the interview, in UTC", () => {
  assert.deepEqual(unfoldedLines(fileFor(sampleInvitation())), [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "PRODID:-//Sapiens//Invitation//EN",
    "CALSCALE:GREGORIAN",
    "METHOD:PUBLISH",
    "BEGIN:VEVENT",
    "UID:q3J8m0Yw2bq1sVfXkT9cUA@sapiens",
    "DTSTAMP:20261128T093000Z",
    "DTSTART:20261204T100000Z",
    "DTEND:20261204T104500Z",
    "SUMMARY:Senior engineer interview\\, Northwind",
    "DESCRIPTION:Open this link: https://example.org/join/#PAYLOAD",
    "URL:https://example.org/join/#PAYLOAD",
    "END:VEVENT",
    "END:VCALENDAR",
    "",
  ]);
});

test("the event ends the invitation's minutes after it starts, across midnight too", () => {
  const file = fileFor(sampleInvitation({ startsAt: "2026-12-31T23:30:00Z", minutes: 480 }));
  assert.ok(unfoldedLines(file).includes("DTEND:20270101T073000Z"));
});

test("the description carries the link", () => {
  const description = unfoldedLines(fileFor(sampleInvitation())).find((line) => line.startsWith("DESCRIPTION:"));
  assert.ok(description.includes(LINK));
});

test("line breaks, commas, semicolons and backslashes in text are escaped", () => {
  const file = fileFor(sampleInvitation({ title: "Design; build" }), "One, two; and\nthree\\four\r\nfive");
  const lines = unfoldedLines(file);
  assert.ok(lines.includes("SUMMARY:Design\\; build\\, Northwind"));
  assert.ok(lines.includes("DESCRIPTION:One\\, two\\; and\\nthree\\\\four\\nfive"));
});

test("every line ends with a carriage return and a line feed", () => {
  const file = fileFor(sampleInvitation());
  assert.ok(file.endsWith("END:VCALENDAR\r\n"));
  assert.equal(file.replaceAll("\r\n", "").includes("\n"), false);
});

test("no line is longer than 75 bytes, and folding never splits a character", () => {
  const description = "Zoë Nguyễn 東京 🙂 ".repeat(40);
  const file = fileFor(sampleInvitation(), description);
  for (const line of file.split("\r\n")) {
    assert.ok(Buffer.byteLength(line, "utf8") <= 75, line);
  }
  assert.ok(unfoldedLines(file).includes(`DESCRIPTION:${description}`));
});

test("the file is named after the interview, without characters a file name cannot hold", () => {
  assert.equal(calendarFileName(sampleInvitation()), "Senior engineer interview.ics");
  assert.equal(calendarFileName(sampleInvitation({ title: "Design/build: round 2?" })), "Design build  round 2.ics");
  assert.equal(calendarFileName(sampleInvitation({ title: "///" })), "Interview.ics");
});

test("the calendar file is held whole in the address the page offers, so that nothing is fetched to save it", () => {
  const file = fileFor(sampleInvitation({ title: "Entrevista: señor & señora #1" }));
  const address = addressHoldingCalendarFile(file);
  assert.match(address, /^data:text\/calendar;charset=utf-8,BEGIN%3AVCALENDAR%0D%0A/);
  assert.equal(decodeURIComponent(address.slice(address.indexOf(",") + 1)), file);
  assert.doesNotMatch(address, /[#&\s]/);
});
