// SPDX-License-Identifier: AGPL-3.0-only
const MINUTES_IN_AN_HOUR = 60;
const MINUTES_IN_A_DAY = 1440;
const HOURS_IN_HALF_A_DAY = 12;
const HOURS_IN_A_DAY = 24;
const TIME_AS_PEOPLE_TYPE_IT = /^(\d{1,2})(?:[:.h ]?(\d{2}))?\s*(?:(a|p)\.?(?:m\.?)?)?$/;

export function timeOfDayFromTyping(typed) {
  const parts = TIME_AS_PEOPLE_TYPE_IT.exec(typed.trim().toLowerCase());
  if (parts === null) {
    return null;
  }
  const [, hourAsTyped, minuteAsTyped = "0", halfOfTheDay] = parts;
  const hour = hourOnATwentyFourHourClock(Number(hourAsTyped), halfOfTheDay);
  const minute = Number(minuteAsTyped);
  return hour === null || minute >= MINUTES_IN_AN_HOUR ? null : timeOfDay(hour * MINUTES_IN_AN_HOUR + minute);
}

export function timesOfDayEvery(minutes) {
  return Array.from({ length: MINUTES_IN_A_DAY / minutes }, (_, step) => timeOfDay(step * minutes));
}

export function lastTimeNotAfter(wanted, timesInOrder) {
  return timesInOrder.findLast((time) => time <= wanted) ?? timesInOrder[0];
}

function hourOnATwentyFourHourClock(hour, halfOfTheDay) {
  if (halfOfTheDay === undefined) {
    return hour < HOURS_IN_A_DAY ? hour : null;
  }
  if (hour < 1 || hour > HOURS_IN_HALF_A_DAY) {
    return null;
  }
  return (hour % HOURS_IN_HALF_A_DAY) + (halfOfTheDay === "p" ? HOURS_IN_HALF_A_DAY : 0);
}

function timeOfDay(minutesSinceMidnight) {
  const hour = Math.floor(minutesSinceMidnight / MINUTES_IN_AN_HOUR);
  const minute = minutesSinceMidnight % MINUTES_IN_AN_HOUR;
  return `${twoDigits(hour)}:${twoDigits(minute)}`;
}

function twoDigits(number) {
  return String(number).padStart(2, "0");
}
