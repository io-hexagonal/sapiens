// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { endOfSession, monthInWords, sessionTimeInWords, weekdayName } from "../assets/local-time.js";

function inWords(startsAt, minutes, timeZone) {
  return sessionTimeInWords(startsAt, minutes, { locale: "en-GB", timeZone });
}

test("a session is said as a day, a start, an end and the time zone they are in", () => {
  assert.match(inWords("2026-12-04T10:00:00Z", 45, "UTC"), /^Friday,? 4 December 2026, 10:00 to 10:45 \(UTC\)$/);
});

test("a session is said in the reader's own time zone", () => {
  assert.match(inWords("2026-12-04T10:00:00Z", 45, "Asia/Tokyo"), /^Friday,? 4 December 2026, 19:00 to 19:45 \(.+\)$/);
});

test("a session that starts on another day where the reader is shows that day", () => {
  assert.match(inWords("2026-12-04T02:00:00Z", 30, "America/Los_Angeles"), /^Thursday,? 3 December 2026, 18:00 to 18:30 /);
});

test("a month is said with its year", () => {
  assert.equal(monthInWords(new Date("2026-12-04T12:00:00Z"), { locale: "en-GB", timeZone: "UTC" }), "December 2026");
});

test("a weekday is named in full or in short", () => {
  const friday = new Date("2026-12-04T12:00:00Z");
  assert.equal(weekdayName(friday, "long", { locale: "en-GB", timeZone: "UTC" }), "Friday");
  assert.equal(weekdayName(friday, "short", { locale: "en-GB", timeZone: "UTC" }), "Fri");
});

test("a session ends its length in minutes after it starts", () => {
  assert.equal(endOfSession(new Date("2026-12-04T10:00:00Z"), 45).toISOString(), "2026-12-04T10:45:00.000Z");
  assert.equal(endOfSession(new Date("2026-12-31T23:30:00Z"), 480).toISOString(), "2027-01-01T07:30:00.000Z");
});
