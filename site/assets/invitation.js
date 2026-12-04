// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToText, bytesToBase64url, textToBase64url } from "./base64url.js";
import { emailAddress } from "./email-address.js";
import { logoDataUrl } from "./logo.js";
import { OBSERVATION_LEVELS } from "./observation.js";
import { POLICIES } from "./policy.js";
import { isAPointOnTheCurve, reportKey } from "./report-key.js";
import { readStrictJson } from "./strict-json.js";
import { exactly, isJsonObject, nullOr, objectWith, oneOf, textMatching, textOfLength, utcTimestamp, wholeNumberBetween } from "./shape.js";

const INVITATION_VERSION = 1;
export const FEWEST_MINUTES = 5;
export const MOST_MINUTES = 480;
export const MOST_CHARACTERS_SHOWN = 120;

export const BYTE_COUNT_OF_AN_INVITATION_ID = 16;
const SIXTEEN_BYTES_AS_BASE64URL = /^[A-Za-z0-9_-]{21}[AQgw]$/;
const APP_LINK_START = "sapiens://invite/";
const JOIN_PAGE_FROM_THE_INVITE_PAGE = "../join/";
const MILLISECONDS_OF_A_TIMESTAMP = /\.\d{3}Z$/;

const textShownToTheCandidate = textOfLength(1, MOST_CHARACTERS_SHOWN);

const checkOfEachField = {
  version: exactly(INVITATION_VERSION),
  id: textMatching(SIXTEEN_BYTES_AS_BASE64URL, "16 random bytes as base64url without padding"),
  company: textShownToTheCandidate,
  logo: nullOr(logoDataUrl()),
  interviewer: textShownToTheCandidate,
  interviewerEmail: emailAddress(),
  title: textShownToTheCandidate,
  startsAt: utcTimestamp(),
  minutes: wholeNumberBetween(FEWEST_MINUTES, MOST_MINUTES),
  policy: oneOf(POLICIES),
  level: oneOf(OBSERVATION_LEVELS),
  reportKey: reportKey(),
};

export const invitationShape = objectWith(checkOfEachField);

export function problemsWithInvitation(value) {
  return invitationShape(value, "invitation");
}

export function fieldsThatBreakTheFormat(invitation) {
  return Object.keys(checkOfEachField).filter((field) => checkOfEachField[field](invitation[field], field).length > 0);
}

export function createInvitation(
  { company, logo, interviewer, interviewerEmail, title, startsAt, minutes, policy, level, reportKey: keyReportsAreSealedTo },
  fillWithRandomBytes = fillFromTheBrowser,
) {
  return {
    version: INVITATION_VERSION,
    id: bytesToBase64url(fillWithRandomBytes(new Uint8Array(BYTE_COUNT_OF_AN_INVITATION_ID))),
    company,
    logo,
    interviewer,
    interviewerEmail,
    title,
    startsAt: utcTimestampToTheSecond(startsAt),
    minutes,
    policy,
    level,
    reportKey: keyReportsAreSealedTo,
  };
}

export function utcTimestampToTheSecond(moment) {
  return moment.toISOString().replace(MILLISECONDS_OF_A_TIMESTAMP, "Z");
}

export function invitationAsItsLinkCarriesIt(invitation) {
  return JSON.stringify(Object.fromEntries(Object.keys(checkOfEachField).map((field) => [field, invitation[field]])));
}

export function encodeInvitation(invitation) {
  return textToBase64url(JSON.stringify(invitation));
}

export function decodeInvitation(payload) {
  if (typeof payload !== "string" || payload === "") {
    return refused("missing");
  }
  const { value, problems: problemsWithHowItIsWritten } = strictJsonFromPayload(payload);
  if (value === undefined) {
    return refused("unreadable");
  }
  if (isJsonObject(value) && Object.hasOwn(value, "version") && value.version !== INVITATION_VERSION) {
    return refused("unknownVersion");
  }
  const problems = [...problemsWithHowItIsWritten, ...problemsWithInvitation(value)];
  return problems.length === 0 ? { invitation: value, refusal: null } : refused("invalid", problems);
}

export async function decodeInvitationTheAppWouldTake(payload) {
  try {
    return await decodedAsThisBrowserCan(payload);
  } catch {
    return refused("browserCannotRead");
  }
}

async function decodedAsThisBrowserCan(payload) {
  const decoded = decodeInvitation(payload);
  if (decoded.invitation === null || (await isAPointOnTheCurve(decoded.invitation.reportKey))) {
    return decoded;
  }
  return refused("invalid", ["invitation.reportKey must be a point on the curve P-256."]);
}

export function linkTheInterviewerSends(payload, addressOfTheInvitePage) {
  return `${new URL(JOIN_PAGE_FROM_THE_INVITE_PAGE, addressOfTheInvitePage).href}#${payload}`;
}

export function linkThatOpensTheApp(payload) {
  return `${APP_LINK_START}${payload}`;
}

export function payloadFromFragment(fragment) {
  return fragment.startsWith("#") ? fragment.slice(1) : fragment;
}

function fillFromTheBrowser(bytes) {
  return crypto.getRandomValues(bytes);
}

function strictJsonFromPayload(payload) {
  const json = base64urlToText(payload);
  return json === null ? { value: undefined, problems: [] } : readStrictJson(json);
}

function refused(reason, problems = []) {
  return { invitation: null, refusal: { reason, problems } };
}
