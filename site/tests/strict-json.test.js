// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { readStrictJson } from "../assets/strict-json.js";

function problemsWith(json) {
  return readStrictJson(json).problems;
}

test("JSON written to the stricter rules is read with no problems", () => {
  const json = '{"version":1,"apps":[{"name":"Helper","seconds":0},{"name":"Editor","seconds":-12}],"finding":null,"isRehearsal":true}';
  assert.deepEqual(readStrictJson(json), { value: JSON.parse(json), problems: [] });
});

test("text that is not JSON has no value", () => {
  for (const text of ["", "{", "not json", '{"a":1,}', undefined]) {
    assert.deepEqual(readStrictJson(text), { value: undefined, problems: [] });
  }
});

test("a number with a fraction or an exponent is a problem, even when it comes to a whole number", () => {
  for (const literal of ["1.0", "4.5e1", "45E0", "1e2", "0.5", "-1.5"]) {
    assert.deepEqual(problemsWith(`{"minutes":${literal}}`), [`The number ${literal} is not written as a whole number.`]);
  }
});

test("minus zero is not a whole number", () => {
  assert.deepEqual(problemsWith("[-0]"), ["The number -0 is not written as a whole number."]);
});

test("a field written twice in one object is a problem", () => {
  assert.deepEqual(problemsWith('{"policy":"notAllowed","policy":"allowed"}'), ['The field "policy" is written more than once in one object.']);
  assert.deepEqual(problemsWith('{"a":{"b":1,"c":[{"b":1}],"b":2}}'), ['The field "b" is written more than once in one object.']);
});

test("a field written twice is found however its name is escaped", () => {
  assert.deepEqual(problemsWith('{"policy":1,"pol\\u0069cy":2}'), ['The field "policy" is written more than once in one object.']);
});

test("the same field name in different objects is not a problem", () => {
  assert.deepEqual(problemsWith('{"a":{"name":"x"},"b":{"name":"y"},"list":[{"name":"z"},{"name":"z"}]}'), []);
});

test("text that looks like a number, a field name or punctuation is left alone", () => {
  assert.deepEqual(problemsWith('{"a":"1.5","b":"a","c":["a","a","{\\"a\\":1e5,"],"d":"quote \\" 2.5 }"}'), []);
});
