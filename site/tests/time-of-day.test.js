// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { lastTimeNotAfter, timeOfDayFromTyping, timesOfDayEvery } from "../assets/time-of-day.js";

test("a time typed in full is kept as the form writes it", () => {
  assert.equal(timeOfDayFromTyping("10:00"), "10:00");
  assert.equal(timeOfDayFromTyping("23:59"), "23:59");
  assert.equal(timeOfDayFromTyping("00:00"), "00:00");
});

test("a time typed loosely is understood", () => {
  assert.equal(timeOfDayFromTyping("9"), "09:00");
  assert.equal(timeOfDayFromTyping(" 9:05 "), "09:05");
  assert.equal(timeOfDayFromTyping("930"), "09:30");
  assert.equal(timeOfDayFromTyping("1030"), "10:30");
  assert.equal(timeOfDayFromTyping("14.15"), "14:15");
  assert.equal(timeOfDayFromTyping("14h45"), "14:45");
});

test("a time typed on a twelve hour clock is understood", () => {
  assert.equal(timeOfDayFromTyping("2pm"), "14:00");
  assert.equal(timeOfDayFromTyping("2:30 PM"), "14:30");
  assert.equal(timeOfDayFromTyping("9 a.m."), "09:00");
  assert.equal(timeOfDayFromTyping("12am"), "00:00");
  assert.equal(timeOfDayFromTyping("12 pm"), "12:00");
  assert.equal(timeOfDayFromTyping("11:45p"), "23:45");
});

test("what is not a time of day is not turned into one", () => {
  for (const typed of ["", "soon", "24:00", "10:60", "13pm", "0am", "10:5", "1:2:3", "-1", "10:00 xm"]) {
    assert.equal(timeOfDayFromTyping(typed), null, typed);
  }
});

test("times every quarter of an hour cover the day in order", () => {
  const times = timesOfDayEvery(15);
  assert.equal(times.length, 96);
  assert.deepEqual(times.slice(0, 5), ["00:00", "00:15", "00:30", "00:45", "01:00"]);
  assert.equal(times.at(-1), "23:45");
  assert.deepEqual(times, [...times].sort());
});

test("the last time not after the one wanted is the step it falls in", () => {
  const times = timesOfDayEvery(15);
  assert.equal(lastTimeNotAfter("10:00", times), "10:00");
  assert.equal(lastTimeNotAfter("10:10", times), "10:00");
  assert.equal(lastTimeNotAfter("23:59", times), "23:45");
  assert.equal(lastTimeNotAfter("00:00", times), "00:00");
});
