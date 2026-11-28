// SPDX-License-Identifier: AGPL-3.0-only
const MILLISECONDS_IN_A_MINUTE = 60000;

export function dayInWords(moment, { locale, timeZone } = {}) {
  return new Intl.DateTimeFormat(locale, { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone }).format(moment);
}

export function monthInWords(moment, { locale, timeZone } = {}) {
  return new Intl.DateTimeFormat(locale, { month: "long", year: "numeric", timeZone }).format(moment);
}

export function weekdayName(moment, length, { locale, timeZone } = {}) {
  return new Intl.DateTimeFormat(locale, { weekday: length, timeZone }).format(moment);
}

export function clockTime(moment, { locale, timeZone } = {}) {
  return new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit", timeZone }).format(moment);
}

export function timeZoneName(moment, { locale, timeZone } = {}) {
  const parts = new Intl.DateTimeFormat(locale, { timeZoneName: "short", timeZone }).formatToParts(moment);
  return parts.find((part) => part.type === "timeZoneName").value;
}

export function endOfSession(start, minutes) {
  return new Date(start.getTime() + minutes * MILLISECONDS_IN_A_MINUTE);
}

export function sessionTimeInWords(startsAt, minutes, place = {}) {
  const start = new Date(startsAt);
  const end = endOfSession(start, minutes);
  return `${dayInWords(start, place)}, ${clockTime(start, place)} to ${clockTime(end, place)} (${timeZoneName(start, place)})`;
}
