// SPDX-License-Identifier: AGPL-3.0-only
const FIELD_NAME_OR_TEXT_OR_NUMBER_OR_PUNCTUATION = /"(?:[^"\\]|\\.)*"|-?\d[\d.eE+-]*|[{}[\],:]/g;
const WHOLE_NUMBER = /^(?:0|-?[1-9]\d*)$/;
const FIELDS_OF_A_LIST = null;

export function readStrictJson(text) {
  const value = jsonFromText(text);
  return { value, problems: value === undefined ? [] : problemsWithHowItIsWritten(text) };
}

function jsonFromText(text) {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

function problemsWithHowItIsWritten(json) {
  const problems = [];
  const fieldsOfEachOpenContainer = [];
  let isFieldNameNext = false;
  for (const [token] of json.matchAll(FIELD_NAME_OR_TEXT_OR_NUMBER_OR_PUNCTUATION)) {
    if (token === "{" || token === "[") {
      fieldsOfEachOpenContainer.push(token === "{" ? new Set() : FIELDS_OF_A_LIST);
      isFieldNameNext = token === "{";
    } else if (token === "}" || token === "]") {
      fieldsOfEachOpenContainer.pop();
      isFieldNameNext = false;
    } else if (token === ",") {
      isFieldNameNext = fieldsOfEachOpenContainer.at(-1) !== FIELDS_OF_A_LIST;
    } else if (token === ":") {
      isFieldNameNext = false;
    } else if (token.startsWith('"') && isFieldNameNext) {
      problems.push(...problemsWithFieldName(JSON.parse(token), fieldsOfEachOpenContainer.at(-1)));
    } else if (!token.startsWith('"')) {
      problems.push(...problemsWithNumber(token));
    }
  }
  return problems;
}

function problemsWithFieldName(name, fieldsAlreadyWritten) {
  if (fieldsAlreadyWritten.has(name)) {
    return [`The field ${JSON.stringify(name)} is written more than once in one object.`];
  }
  fieldsAlreadyWritten.add(name);
  return [];
}

function problemsWithNumber(literal) {
  return WHOLE_NUMBER.test(literal) ? [] : [`The number ${literal} is not written as a whole number.`];
}
