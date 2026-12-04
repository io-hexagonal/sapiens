// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { textToBase64url } from "../assets/base64url.js";
import {
  linkThatOpensTheApp,
  createInvitation,
  decodeInvitation,
  decodeInvitationTheAppWouldTake,
  encodeInvitation,
  fieldsThatBreakTheFormat,
  invitationAsItsLinkCarriesIt,
  linkTheInterviewerSends,
  payloadFromFragment,
  problemsWithInvitation,
  utcTimestampToTheSecond,
} from "../assets/invitation.js";
import { sampleInvitation, without } from "./samples.js";
import { sharedFormatFixture } from "./shared-fixtures.js";

const INVITATION_FIELDS = ["version", "id", "company", "logo", "interviewer", "interviewerEmail", "title", "startsAt", "minutes", "policy", "level", "reportKey"];
const NAMES_SHOWN_TO_THE_CANDIDATE = ["company", "interviewer", "title"];

function isRefused(changes) {
  return problemsWithInvitation(sampleInvitation(changes)).length > 0;
}

test("the invitation in the specification is accepted", () => {
  assert.deepEqual(problemsWithInvitation(sampleInvitation()), []);
});

test("something that is not an object is refused", () => {
  for (const value of [null, [], "invitation", 1, undefined]) {
    assert.deepEqual(problemsWithInvitation(value), ["invitation must be an object."]);
  }
});

test("each field is required", () => {
  for (const field of INVITATION_FIELDS) {
    assert.deepEqual(problemsWithInvitation(without(sampleInvitation(), field)), [`invitation.${field} is missing.`]);
  }
});

test("a field the format does not know is refused", () => {
  assert.deepEqual(problemsWithInvitation(sampleInvitation({ candidate: "Sam" })), [
    "invitation.candidate is not a field this version knows.",
  ]);
});

test("the logo is null or a small PNG or WebP image written as a data URL", () => {
  assert.ok(!isRefused({ logo: null }));
  assert.ok(!isRefused({ logo: "data:image/webp;base64,UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==" }));
  assert.ok(isRefused({ logo: "" }));
  assert.ok(isRefused({ logo: "data:image/svg+xml;base64,PHN2Zy8+" }));
  assert.ok(isRefused({ logo: "https://example.org/logo.png" }));
});

test("the version must be the number 1", () => {
  assert.ok(isRefused({ version: 2 }));
  assert.ok(isRefused({ version: 0 }));
  assert.ok(isRefused({ version: "1" }));
});

test("the id must be 16 bytes as base64url without padding", () => {
  assert.ok(!isRefused({ id: "AAAAAAAAAAAAAAAAAAAAAA" }));
  assert.ok(!isRefused({ id: "-_-_-_-_-_-_-_-_-_-_-w" }));
  assert.ok(isRefused({ id: "q3J8m0Yw2bq1sVfXkT9cU" }));
  assert.ok(isRefused({ id: "q3J8m0Yw2bq1sVfXkT9cUAA" }));
  assert.ok(isRefused({ id: "q3J8m0Yw2bq1sVfXkT9cUA==" }));
  assert.ok(isRefused({ id: "q3J8m0Yw2bq1sVfXkT9c+A" }));
  assert.ok(isRefused({ id: "q3J8m0Yw2bq1sVfXkT9cUB" }));
  assert.ok(isRefused({ id: "" }));
  assert.ok(isRefused({ id: 12 }));
});

test("each name shown to the candidate holds 1 to 120 characters", () => {
  for (const field of NAMES_SHOWN_TO_THE_CANDIDATE) {
    assert.ok(isRefused({ [field]: "" }), `${field} empty`);
    assert.ok(!isRefused({ [field]: "N" }), `${field} of 1`);
    assert.ok(!isRefused({ [field]: "N".repeat(120) }), `${field} of 120`);
    assert.ok(isRefused({ [field]: "N".repeat(121) }), `${field} of 121`);
    assert.ok(isRefused({ [field]: 7 }), `${field} as a number`);
    assert.ok(isRefused({ [field]: null }), `${field} as null`);
  }
});

test("the length of a name is counted in characters, not in bytes or code units", () => {
  assert.ok(!isRefused({ company: "é".repeat(120) }));
  assert.ok(!isRefused({ company: "🙂".repeat(120) }));
  assert.ok(isRefused({ company: "🙂".repeat(121) }));
});

test("the start must be a real time in UTC, written in ISO 8601 with a Z", () => {
  assert.ok(!isRefused({ startsAt: "2026-12-04T10:00:00Z" }));
  assert.ok(!isRefused({ startsAt: "2026-12-04T10:00:00.250Z" }));
  assert.ok(!isRefused({ startsAt: "2028-02-29T23:59:59Z" }));
  assert.ok(isRefused({ startsAt: "2026-12-04T10:00:00" }));
  assert.ok(isRefused({ startsAt: "2026-12-04T10:00:00+01:00" }));
  assert.ok(isRefused({ startsAt: "2026-12-04T10:00Z" }));
  assert.ok(isRefused({ startsAt: "2026-12-04 10:00:00Z" }));
  assert.ok(isRefused({ startsAt: "2026-12-04" }));
  assert.ok(isRefused({ startsAt: "2026-02-30T10:00:00Z" }));
  assert.ok(isRefused({ startsAt: "2026-13-01T10:00:00Z" }));
  assert.ok(isRefused({ startsAt: "2026-12-04T24:00:00Z" }));
  assert.ok(isRefused({ startsAt: "2026-12-04T10:60:00Z" }));
  assert.ok(isRefused({ startsAt: 1796378400 }));
});

test("the length is a whole number of minutes from 5 to 480", () => {
  assert.ok(isRefused({ minutes: 4 }));
  assert.ok(!isRefused({ minutes: 5 }));
  assert.ok(!isRefused({ minutes: 480 }));
  assert.ok(isRefused({ minutes: 481 }));
  assert.ok(isRefused({ minutes: 45.5 }));
  assert.ok(isRefused({ minutes: "45" }));
  assert.ok(isRefused({ minutes: null }));
});

test("the policy is one of the three choices and has no default", () => {
  for (const policy of ["notAllowed", "allowedIfDisclosed", "allowed"]) {
    assert.ok(!isRefused({ policy }), policy);
  }
  assert.ok(isRefused({ policy: "NotAllowed" }));
  assert.ok(isRefused({ policy: "" }));
  assert.ok(isRefused({ policy: null }));
});

test("the level is standard or full", () => {
  assert.ok(!isRefused({ level: "standard" }));
  assert.ok(!isRefused({ level: "full" }));
  assert.ok(isRefused({ level: "everything" }));
});

test("every problem is reported, not only the first", () => {
  assert.equal(problemsWithInvitation(sampleInvitation({ minutes: 4, level: "everything", extra: true })).length, 3);
});

test("a made invitation follows the format, with its fields in the order of the specification", () => {
  const invitation = createInvitation({
    company: "Northwind",
    logo: null,
    interviewer: "Dana Okafor",
    interviewerEmail: "dana.okafor@northwind.example",
    title: "Senior engineer interview",
    startsAt: new Date("2026-12-04T11:00:00+01:00"),
    minutes: 45,
    policy: "allowedIfDisclosed",
    level: "full",
    reportKey: sampleInvitation().reportKey,
  });
  assert.deepEqual(problemsWithInvitation(invitation), []);
  assert.deepEqual(Object.keys(invitation), INVITATION_FIELDS);
  assert.equal(invitation.startsAt, "2026-12-04T10:00:00Z");
});

test("the id of a made invitation is the 16 random bytes it was given", () => {
  const countingBytes = (bytes) => bytes.map((_, index) => index);
  const invitation = createInvitation(sampleInvitation({ startsAt: new Date("2026-12-04T10:00:00Z") }), countingBytes);
  assert.equal(invitation.id, "AAECAwQFBgcICQoLDA0ODw");
});

test("two made invitations do not share an id", () => {
  const details = sampleInvitation({ startsAt: new Date("2026-12-04T10:00:00Z") });
  assert.notEqual(createInvitation(details).id, createInvitation(details).id);
});

test("a start time is written in UTC to the second", () => {
  assert.equal(utcTimestampToTheSecond(new Date("2026-12-04T10:00:00.789Z")), "2026-12-04T10:00:00Z");
});

test("the payload is the JSON as UTF-8 in base64url without padding", () => {
  const payload = encodeInvitation(sampleInvitation());
  assert.match(payload, /^[A-Za-z0-9_-]+$/);
  assert.equal(Buffer.from(payload, "base64url").toString("utf8"), JSON.stringify(sampleInvitation()));
});

test("an invitation comes back unchanged from its payload", () => {
  const invitation = sampleInvitation();
  assert.deepEqual(decodeInvitation(encodeInvitation(invitation)), { invitation, refusal: null });
});

test("names with characters outside ASCII come back unchanged", () => {
  const invitation = sampleInvitation({ company: "Åkesson & Søn", interviewer: "Zoë Nguyễn 🙂", title: "面接: シニアエンジニア" });
  assert.deepEqual(decodeInvitation(encodeInvitation(invitation)).invitation, invitation);
});

test("a missing payload is refused as missing", () => {
  assert.equal(decodeInvitation("").refusal.reason, "missing");
  assert.equal(decodeInvitation(undefined).refusal.reason, "missing");
});

test("a payload that is not base64url, not UTF-8 or not JSON is refused as unreadable", () => {
  const payload = encodeInvitation(sampleInvitation());
  assert.equal(decodeInvitation("not a payload").refusal.reason, "unreadable");
  assert.equal(decodeInvitation(`${payload}=`).refusal.reason, "unreadable");
  assert.equal(decodeInvitation("__8").refusal.reason, "unreadable");
  assert.equal(decodeInvitation(textToBase64url("{")).refusal.reason, "unreadable");
  assert.equal(decodeInvitation(payload.slice(0, 40)).refusal.reason, "unreadable");
});

test("a version this page does not know is refused as an unknown version", () => {
  assert.deepEqual(decodeInvitation(encodeInvitation(sampleInvitation({ version: 2 }))), {
    invitation: null,
    refusal: { reason: "unknownVersion", problems: [] },
  });
});

test("a readable payload that breaks the format is refused with its problems", () => {
  assert.deepEqual(decodeInvitation(encodeInvitation(sampleInvitation({ minutes: 481, note: "hello" }))).refusal, {
    reason: "invalid",
    problems: ["invitation.note is not a field this version knows.", "invitation.minutes must be a whole number from 5 to 480."],
  });
  assert.equal(decodeInvitation(textToBase64url("[]")).refusal.reason, "invalid");
  assert.equal(decodeInvitation(textToBase64url("{}")).refusal.reason, "invalid");
});

test("the two links of the invitation as specified are the ones the core reads it from", () => {
  const links = sharedFormatFixture("invitation-links.json");
  const payload = encodeInvitation(sharedFormatFixture("invitation.json"));
  assert.equal(linkTheInterviewerSends(payload, links.pageTheInvitationIsMadeOn), links.linkTheInterviewerSends);
  assert.equal(linkThatOpensTheApp(payload), links.linkThatOpensTheApp);
});

test("the payload is what follows the # of the address", () => {
  assert.equal(payloadFromFragment("#PAYLOAD"), "PAYLOAD");
  assert.equal(payloadFromFragment(""), "");
});

function payloadOfJson(json) {
  return textToBase64url(json);
}

test("a whole number written with a fraction or an exponent is refused, as the app refuses it", () => {
  const json = JSON.stringify(sampleInvitation());
  for (const [written, rewritten] of [['"version":1', '"version":1.0'], ['"minutes":45', '"minutes":4.5e1'], ['"minutes":45', '"minutes":45E0']]) {
    const literal = rewritten.split(":")[1];
    assert.deepEqual(decodeInvitation(payloadOfJson(json.replace(written, rewritten))).refusal, {
      reason: "invalid",
      problems: [`The number ${literal} is not written as a whole number.`],
    });
  }
});

test("a field written twice is refused, whichever value comes last", () => {
  const json = JSON.stringify(sampleInvitation()).replace('"policy":"notAllowed"', '"policy":"notAllowed","policy":"allowed"');
  assert.deepEqual(decodeInvitation(payloadOfJson(json)).refusal, {
    reason: "invalid",
    problems: ['The field "policy" is written more than once in one object.'],
  });
});

test("a name that is not well-formed text is refused", () => {
  for (const field of NAMES_SHOWN_TO_THE_CANDIDATE) {
    assert.ok(isRefused({ [field]: "\ud800" }), field);
    assert.ok(isRefused({ [field]: "Dana \udc00 Okafor" }), field);
  }
  const json = JSON.stringify(sampleInvitation()).replace('"company":"Northwind"', '"company":"\\ud800"');
  assert.equal(decodeInvitation(payloadOfJson(json)).refusal.reason, "invalid");
});

test("the fields that break the format are named, so that a form can point at them", () => {
  assert.deepEqual(fieldsThatBreakTheFormat(sampleInvitation()), []);
  assert.deepEqual(fieldsThatBreakTheFormat(sampleInvitation({ company: "", minutes: 4 })), ["company", "minutes"]);
});

test("the join page takes the invitation as specified, which the app would take", async () => {
  const { invitation, refusal } = await decodeInvitationTheAppWouldTake(encodeInvitation(sampleInvitation()));
  assert.equal(refusal, null);
  assert.deepEqual(invitation, sampleInvitation());
});

test("the join page refuses an invitation whose report key is no point on the curve, as the app does, though its format is right", async () => {
  const offTheCurve = Buffer.from(Uint8Array.of(4, ...new Uint8Array(64).fill(1))).toString("base64url");
  const payload = encodeInvitation(sampleInvitation({ reportKey: offTheCurve }));
  assert.equal(decodeInvitation(payload).refusal, null);
  const { invitation, refusal } = await decodeInvitationTheAppWouldTake(payload);
  assert.equal(invitation, null);
  assert.deepEqual(refusal, { reason: "invalid", problems: ["invitation.reportKey must be a point on the curve P-256."] });
});

test("the join page refuses what the format refuses for the same reason", async () => {
  assert.equal((await decodeInvitationTheAppWouldTake("")).refusal.reason, "missing");
  assert.equal((await decodeInvitationTheAppWouldTake(textToBase64url("not json"))).refusal.reason, "unreadable");
});

test("in a browser that lacks what reading an invitation needs, the join page refuses it in words and nothing is thrown", async () => {
  const wellFormed = String.prototype.isWellFormed;
  try {
    delete String.prototype.isWellFormed;
    const { invitation, refusal } = await decodeInvitationTheAppWouldTake(encodeInvitation(sampleInvitation()));
    assert.equal(invitation, null);
    assert.deepEqual(refusal, { reason: "browserCannotRead", problems: [] });
  } finally {
    String.prototype.isWellFormed = wellFormed;
  }
  assert.equal((await decodeInvitationTheAppWouldTake(encodeInvitation(sampleInvitation()))).refusal, null);
});

test("an invitation as its link carries it is its JSON with the fields in the order of the specification, whatever order they are held in", () => {
  const invitation = sampleInvitation();
  assert.equal(invitationAsItsLinkCarriesIt(invitation), JSON.stringify(invitation));
  assert.equal(invitationAsItsLinkCarriesIt(Object.fromEntries(Object.entries(invitation).reverse())), JSON.stringify(invitation));
  assert.equal(textToBase64url(invitationAsItsLinkCarriesIt(invitation)), encodeInvitation(invitation));
});
