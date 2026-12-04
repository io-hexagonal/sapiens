// SPDX-License-Identifier: AGPL-3.0-only
import { REFUSAL_OF_AN_UNREADABLE_REPORT, readReport } from "./report.js";
import { openSealedReport } from "./sealed-report.js";
import { textOfUtf8 } from "./utf8.js";

const REFUSAL_OF_BYTES_WITH_NO_SEAL = "notSealed";
const REFUSAL_OF_A_BROWSER_THAT_CANNOT_READ_REPORTS = Object.freeze({ reason: "browserCannotRead", problems: Object.freeze([]) });

export async function readReportBytes(bytes, keptKeysHeldFor) {
  try {
    return await readAsThisBrowserCan(bytes, keptKeysHeldFor);
  } catch {
    return { report: null, refusal: REFUSAL_OF_A_BROWSER_THAT_CANNOT_READ_REPORTS, isSealed: false, keptKey: null };
  }
}

async function readAsThisBrowserCan(bytes, keptKeysHeldFor) {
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
