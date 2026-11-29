// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes } from "./base64url.js";
import { payloadFromFragment } from "./invitation.js";
import { START_OF_A_KEPT_KEY_IN_A_FRAGMENT, keptKeyInReadingLink } from "./reading-key.js";

export function carriesAKeptKey(fragment) {
  return payloadFromFragment(fragment).startsWith(START_OF_A_KEPT_KEY_IN_A_FRAGMENT);
}

export function keptKeyInFragment(fragment) {
  return keptKeyInReadingLink(`#${payloadFromFragment(fragment)}`);
}

export function carriesAReport(fragment) {
  return payloadFromFragment(fragment) !== "" && !carriesAKeptKey(fragment);
}

export function reportBytesInFragment(fragment) {
  return base64urlToBytes(payloadFromFragment(fragment));
}
