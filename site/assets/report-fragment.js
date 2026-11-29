// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToBytes } from "./base64url.js";
import { payloadFromFragment } from "./invitation.js";

export function carriesAReport(fragment) {
  return payloadFromFragment(fragment) !== "";
}

export function reportBytesInFragment(fragment) {
  return base64urlToBytes(payloadFromFragment(fragment));
}
