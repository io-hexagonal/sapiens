// SPDX-License-Identifier: AGPL-3.0-only
import { base64urlToText } from "./base64url.js";
import { payloadFromFragment } from "./invitation.js";
import { REFUSAL_OF_AN_UNREADABLE_REPORT, readReport } from "./report.js";

export function carriesAReport(fragment) {
  return payloadFromFragment(fragment) !== "";
}

export function readReportInFragment(fragment) {
  const reportText = base64urlToText(payloadFromFragment(fragment));
  return reportText === null ? REFUSAL_OF_AN_UNREADABLE_REPORT : readReport(reportText);
}
