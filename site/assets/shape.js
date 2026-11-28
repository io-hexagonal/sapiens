// SPDX-License-Identifier: AGPL-3.0-only
const UTC_TIMESTAMP = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,9})?Z$/;
const LENGTH_OF_DATE_AND_TIME_TO_THE_SECOND = 19;

export function isJsonObject(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function objectWith(checksByField) {
  return (value, path) => {
    if (!isJsonObject(value)) {
      return [`${path} must be an object.`];
    }
    const missing = Object.keys(checksByField)
      .filter((field) => !Object.hasOwn(value, field))
      .map((field) => `${path}.${field} is missing.`);
    const unknown = Object.keys(value)
      .filter((field) => !Object.hasOwn(checksByField, field))
      .map((field) => `${path}.${field} is not a field this version knows.`);
    const wrong = Object.entries(checksByField)
      .filter(([field]) => Object.hasOwn(value, field))
      .flatMap(([field, check]) => check(value[field], `${path}.${field}`));
    return [...missing, ...unknown, ...wrong];
  };
}

export function listOf(checkItem) {
  return (value, path) => {
    if (!Array.isArray(value)) {
      return [`${path} must be a list.`];
    }
    return value.flatMap((item, index) => checkItem(item, `${path}[${index}]`));
  };
}

export function nullOr(check) {
  return (value, path) => (value === null ? [] : check(value, path));
}

export function exactly(expected) {
  return (value, path) => (value === expected ? [] : [`${path} must be ${JSON.stringify(expected)}.`]);
}

export function oneOf(allowed) {
  return (value, path) => (allowed.includes(value) ? [] : [`${path} must be one of: ${allowed.join(", ")}.`]);
}

export function text() {
  return (value, path) => (isWellFormedText(value) ? [] : [`${path} must be text.`]);
}

export function textOfLength(fewestCharacters, mostCharacters) {
  return (value, path) => {
    const isWithinLength =
      isWellFormedText(value) &&
      countCharacters(value) >= fewestCharacters &&
      countCharacters(value) <= mostCharacters;
    return isWithinLength ? [] : [`${path} must be text of ${fewestCharacters} to ${mostCharacters} characters.`];
  };
}

export function textMatching(pattern, description) {
  return (value, path) =>
    typeof value === "string" && pattern.test(value) ? [] : [`${path} must be ${description}.`];
}

export function wholeNumberBetween(smallest, largest) {
  return (value, path) =>
    Number.isInteger(value) && value >= smallest && value <= largest
      ? []
      : [`${path} must be a whole number from ${smallest} to ${largest}.`];
}

export function countOfSeconds(mostSeconds) {
  return (value, path) =>
    Number.isSafeInteger(value) && value >= 0 && value <= mostSeconds
      ? []
      : [`${path} must be a whole number of seconds from 0 to ${mostSeconds}.`];
}

export function trueOrFalse() {
  return (value, path) => (typeof value === "boolean" ? [] : [`${path} must be true or false.`]);
}

export function utcTimestamp() {
  return (value, path) =>
    isUtcTimestamp(value) ? [] : [`${path} must be a time in UTC, written like 2026-12-04T10:00:00Z.`];
}

function isUtcTimestamp(value) {
  if (typeof value !== "string" || !UTC_TIMESTAMP.test(value)) {
    return false;
  }
  const moment = new Date(value);
  if (Number.isNaN(moment.getTime())) {
    return false;
  }
  const dateAndTime = value.slice(0, LENGTH_OF_DATE_AND_TIME_TO_THE_SECOND);
  return moment.toISOString().slice(0, LENGTH_OF_DATE_AND_TIME_TO_THE_SECOND) === dateAndTime;
}

function isWellFormedText(value) {
  return typeof value === "string" && value.isWellFormed();
}

function countCharacters(value) {
  return Array.from(value).length;
}
