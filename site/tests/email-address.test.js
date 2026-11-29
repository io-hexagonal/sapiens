// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { emailAddress, isEmailAddress } from "../assets/email-address.js";

test("a name, an @ and a domain with a dot is an address", () => {
  for (const address of ["dana.okafor@northwind.example", "d@n.io", "o'brien+hiring@mail.north-wind.example"]) {
    assert.ok(isEmailAddress(address), address);
  }
});

test("an address needs one @ with a name before it", () => {
  for (const other of ["", "northwind.example", "@northwind.example", "dana@okafor@northwind.example"]) {
    assert.ok(!isEmailAddress(other), other);
  }
});

test("a name holds letters, digits and the marks a browser's own email field accepts, and nothing else", () => {
  for (const other of ["dana okafor@northwind.example", "dana,ola@northwind.example", "<dana>@northwind.example", "d\u00e1na@northwind.example", "dana\n@northwind.example"]) {
    assert.ok(!isEmailAddress(other), other);
  }
});

test("a domain needs a dot, and labels of 1 to 63 letters, digits and inner hyphens", () => {
  const refused = ["dana@localhost", "dana@northwind.", "dana@.example", "dana@north..example", "dana@-northwind.example", "dana@northwind-.example", "dana@north_wind.example", "dana@northwind.example?subject=x", "dana@northwind.example\n"];
  for (const other of refused) {
    assert.ok(!isEmailAddress(other), other);
  }
  assert.ok(isEmailAddress(`dana@${"n".repeat(63)}.example`));
  assert.ok(!isEmailAddress(`dana@${"n".repeat(64)}.example`));
});

test("an address may be 254 characters and not one more", () => {
  const domain = `${"n".repeat(60)}.${"n".repeat(60)}.${"n".repeat(60)}.example`;
  const longest = `${"d".repeat(254 - 1 - domain.length)}@${domain}`;
  assert.equal(longest.length, 254);
  assert.ok(isEmailAddress(longest));
  assert.ok(!isEmailAddress(`d${longest}`));
});

test("something that is not text is not an address, and the problem names the field", () => {
  for (const other of [null, undefined, 7, ["dana@northwind.example"]]) {
    assert.ok(!isEmailAddress(other));
  }
  assert.deepEqual(emailAddress()("dana@northwind.example", "invitation.interviewerEmail"), []);
  assert.match(emailAddress()("dana", "invitation.interviewerEmail")[0], /^invitation\.interviewerEmail must be an email address/);
});
