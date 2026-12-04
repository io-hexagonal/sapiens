// SPDX-License-Identifier: AGPL-3.0-only
import { titleAsFileName } from "./file-name.js";
import { keptKeyInText } from "./reading-key.js";
import { MARKER_OF_A_SEALED_REPORT } from "./sealed-report-marker.js";
import { textOfUtf8 } from "./utf8.js";

const LINE_ENDING = "\r\n";
const MOST_BYTES_OF_A_READING_KEY_FILE = 8192;

export function readingKeyFile({ invitation, keptKey }) {
  return [
    `Sapiens reading key for "${invitation.title}", ${invitation.company}`,
    "",
    "Only this key opens the sealed report of this one invitation.",
    "To use it, drop this file on the Read a report page of Sapiens, or paste the line below into the field that page shows.",
    "Keep this file where only you can reach it, and send it to nobody: whoever has the key can read the report.",
    "",
    keptKey,
    "",
  ].join(LINE_ENDING);
}

export function addressHoldingReadingKeyFile(file) {
  return `data:text/plain;charset=utf-8,${encodeURIComponent(file)}`;
}

export function readingKeyFileName(invitation) {
  return `${titleAsFileName(invitation.title)}, Sapiens reading key.txt`;
}

export function keptKeyInFile(bytes) {
  if (bytes.length > MOST_BYTES_OF_A_READING_KEY_FILE) {
    return null;
  }
  const text = textOfUtf8(bytes);
  return text === null || text.startsWith(MARKER_OF_A_SEALED_REPORT) ? null : keptKeyInText(text);
}
