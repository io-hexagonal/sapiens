// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  areInTheSameMonth,
  dayOf,
  dayOfTheMonth,
  daysLater,
  daysOfItsWeek,
  firstDayOfItsWeek,
  firstWeekdayOf,
  lastDayOfItsWeek,
  monthsLater,
  noonOn,
  weeksOfItsMonth,
} from "../assets/days.js";

const SUNDAY = 0;
const MONDAY = 1;
const SATURDAY = 6;

test("a day is written as the form writes it, from the calendar where the visitor is", () => {
  assert.equal(dayOf(new Date(2026, 11, 4, 23, 59)), "2026-12-04");
  assert.equal(dayOf(new Date(2026, 0, 1, 0, 0)), "2026-01-01");
});

test("noon on a day is on that day where the visitor is", () => {
  const noon = noonOn("2026-12-04");
  assert.deepEqual([noon.getFullYear(), noon.getMonth(), noon.getDate(), noon.getHours()], [2026, 11, 4, 12]);
  assert.equal(dayOf(noonOn("2026-03-29")), "2026-03-29");
});

test("the day of the month is its number", () => {
  assert.equal(dayOfTheMonth("2026-12-04"), 4);
  assert.equal(dayOfTheMonth("2026-12-31"), 31);
});

test("days later crosses months, years and leap days", () => {
  assert.equal(daysLater("2026-12-04", 1), "2026-12-05");
  assert.equal(daysLater("2026-12-04", -7), "2026-11-27");
  assert.equal(daysLater("2026-12-31", 1), "2027-01-01");
  assert.equal(daysLater("2028-02-28", 1), "2028-02-29");
  assert.equal(daysLater("2026-03-28", 2), "2026-03-30");
});

test("months later keeps the day of the month when that month has it", () => {
  assert.equal(monthsLater("2026-12-04", 1), "2027-01-04");
  assert.equal(monthsLater("2026-12-04", -1), "2026-11-04");
  assert.equal(monthsLater("2026-12-04", 12), "2027-12-04");
});

test("months later stops at the last day of a shorter month", () => {
  assert.equal(monthsLater("2027-01-31", 1), "2027-02-28");
  assert.equal(monthsLater("2028-01-31", 1), "2028-02-29");
  assert.equal(monthsLater("2026-12-31", -1), "2026-11-30");
});

test("two days are in the same month only when the year matches too", () => {
  assert.equal(areInTheSameMonth("2026-12-04", "2026-12-31"), true);
  assert.equal(areInTheSameMonth("2026-12-04", "2027-12-04"), false);
  assert.equal(areInTheSameMonth("2026-12-01", "2026-11-30"), false);
});

test("a week runs from the first weekday the visitor's calendar uses", () => {
  assert.equal(firstDayOfItsWeek("2026-12-04", MONDAY), "2026-11-30");
  assert.equal(lastDayOfItsWeek("2026-12-04", MONDAY), "2026-12-06");
  assert.equal(firstDayOfItsWeek("2026-12-04", SUNDAY), "2026-11-29");
  assert.equal(lastDayOfItsWeek("2026-12-04", SUNDAY), "2026-12-05");
  assert.equal(firstDayOfItsWeek("2026-12-04", SATURDAY), "2026-11-28");
  assert.equal(firstDayOfItsWeek("2026-11-30", MONDAY), "2026-11-30");
});

test("the days of a week are its seven days in order", () => {
  assert.deepEqual(daysOfItsWeek("2026-12-04", MONDAY), ["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
});

test("the weeks of a month hold every day of it once, under its weekday", () => {
  const weeks = weeksOfItsMonth("2026-12-04", MONDAY);
  assert.equal(weeks.length, 5);
  assert.deepEqual(weeks[0], [null, "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
  assert.deepEqual(weeks[4], ["2026-12-28", "2026-12-29", "2026-12-30", "2026-12-31", null, null, null]);
  assert.equal(weeks.flat().filter((day) => day !== null).length, 31);
});

test("a month takes four, five or six weeks, by where its first day falls", () => {
  assert.equal(weeksOfItsMonth("2027-02-10", MONDAY).length, 4);
  assert.equal(weeksOfItsMonth("2026-12-04", SUNDAY).length, 5);
  assert.equal(weeksOfItsMonth("2026-08-15", MONDAY).length, 6);
  assert.equal(weeksOfItsMonth("2026-08-15", MONDAY)[5][0], "2026-08-31");
});

test("the first weekday is the locale's, counted with Sunday as zero", () => {
  assert.equal(firstWeekdayOf("en-GB", () => ({ firstDay: 1 })), MONDAY);
  assert.equal(firstWeekdayOf("en-US", () => ({ firstDay: 7 })), SUNDAY);
  assert.equal(firstWeekdayOf("ar-EG", () => ({ firstDay: 6 })), SATURDAY);
});

test("the first weekday is Monday where the browser does not say", () => {
  assert.equal(firstWeekdayOf("en-GB", () => undefined), MONDAY);
});

test("the first weekday is read from Intl when nothing else is given", () => {
  assert.ok([SUNDAY, MONDAY].includes(firstWeekdayOf("en-US")));
  assert.equal(firstWeekdayOf("en-GB"), MONDAY);
});
