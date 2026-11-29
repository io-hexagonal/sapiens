// SPDX-License-Identifier: AGPL-3.0-only
import { REFUSAL_OF_AN_UNREADABLE_REPORT, readReport } from "./report.js";
import { openSealedReport } from "./sealed-report.js";
import { textOfUtf8 } from "./utf8.js";

const REFUSAL_OF_BYTES_WITH_NO_SEAL = "notSealed";

export async function readReportBytes(bytes, keptKeysHeldFor) {
  if (bytes === null) {
    return { ...REFUSAL_OF_AN_UNREADABLE_REPORT, isSealed: false, keptKey: null };
  }
  const opening = await openSealedReport(bytes, keptKeysHeldFor);
  if (opening.refusal?.reason !== REFUSAL_OF_BYTES_WITH_NO_SEAL) {
    return { ...opening, isSealed: true };
  }
  const plainText = textOfUtf8(bytes);
  return { ...(plainText === null ? REFUSAL_OF_AN_UNREADABLE_REPORT : readReport(plainText)), isSealed: false, keptKey: null };
}
