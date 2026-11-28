// SPDX-License-Identifier: AGPL-3.0-only
const MILLISECONDS_IN_A_DAY = 86400000;
const DAYS_IN_A_WEEK = 7;
const MONDAY = 1;
const HOUR_OF_NOON = 12;

export function dayOf(moment) {
  return dayAtUtcMidnight(new Date(Date.UTC(moment.getFullYear(), moment.getMonth(), moment.getDate())));
}

export function noonOn(day) {
  const [year, month, dayOfTheMonth] = day.split("-").map(Number);
  return new Date(year, month - 1, dayOfTheMonth, HOUR_OF_NOON);
}

export function dayOfTheMonth(day) {
  return utcMidnightOn(day).getUTCDate();
}

export function daysLater(day, count) {
  return dayAtUtcMidnight(new Date(utcMidnightOn(day).getTime() + count * MILLISECONDS_IN_A_DAY));
}

export function monthsLater(day, count) {
  const start = utcMidnightOn(day);
  const lastDayOfThatMonth = new Date(Date.UTC(start.getUTCFullYear(), start.getUTCMonth() + count + 1, 0));
  const dayThatExistsInThatMonth = Math.min(start.getUTCDate(), lastDayOfThatMonth.getUTCDate());
  return dayAtUtcMidnight(new Date(Date.UTC(lastDayOfThatMonth.getUTCFullYear(), lastDayOfThatMonth.getUTCMonth(), dayThatExistsInThatMonth)));
}

export function areInTheSameMonth(day, otherDay) {
  return monthOf(day) === monthOf(otherDay);
}

export function firstDayOfItsWeek(day, firstWeekday) {
  const daysIntoTheWeek = (utcMidnightOn(day).getUTCDay() - firstWeekday + DAYS_IN_A_WEEK) % DAYS_IN_A_WEEK;
  return daysLater(day, -daysIntoTheWeek);
}

export function lastDayOfItsWeek(day, firstWeekday) {
  return daysLater(firstDayOfItsWeek(day, firstWeekday), DAYS_IN_A_WEEK - 1);
}

export function daysOfItsWeek(day, firstWeekday) {
  const firstDay = firstDayOfItsWeek(day, firstWeekday);
  return Array.from({ length: DAYS_IN_A_WEEK }, (_, daysIn) => daysLater(firstDay, daysIn));
}

export function weeksOfItsMonth(day, firstWeekday) {
  const firstDayOfTheMonth = `${monthOf(day)}-01`;
  const lastDayOfTheMonth = daysLater(monthsLater(firstDayOfTheMonth, 1), -1);
  const weeks = [];
  for (let dayInTheWeek = firstDayOfTheMonth; firstDayOfItsWeek(dayInTheWeek, firstWeekday) <= lastDayOfTheMonth; dayInTheWeek = daysLater(dayInTheWeek, DAYS_IN_A_WEEK)) {
    weeks.push(daysOfItsWeek(dayInTheWeek, firstWeekday).map((dayOfTheWeek) => (areInTheSameMonth(dayOfTheWeek, day) ? dayOfTheWeek : null)));
  }
  return weeks;
}

export function firstWeekdayOf(locale, weekInfoOf = weekInfoWhereIntlGivesIt) {
  const firstDayCountedFromMonday = weekInfoOf(locale)?.firstDay;
  return firstDayCountedFromMonday === undefined ? MONDAY : firstDayCountedFromMonday % DAYS_IN_A_WEEK;
}

function weekInfoWhereIntlGivesIt(locale) {
  const described = new Intl.Locale(locale);
  return described.getWeekInfo?.() ?? described.weekInfo;
}

function monthOf(day) {
  return day.slice(0, 7);
}

function utcMidnightOn(day) {
  return new Date(`${day}T00:00:00Z`);
}

function dayAtUtcMidnight(moment) {
  return moment.toISOString().slice(0, 10);
}
