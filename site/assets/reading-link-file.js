// SPDX-License-Identifier: AGPL-3.0-only
import { titleAsFileName } from "./file-name.js";

const LINE_ENDING = "\r\n";

export function readingLinkFile({ invitation, readingLink }) {
  return [
    `Sapiens reading link for "${invitation.title}", ${invitation.company}`,
    "",
    "It opens the sealed report of this one invitation, in any browser.",
    "Keep this file where only you can reach it, and send it to nobody: whoever has the link can read the report.",
    "",
    readingLink,
    "",
  ].join(LINE_ENDING);
}

export function addressHoldingReadingLinkFile(file) {
  return `data:text/plain;charset=utf-8,${encodeURIComponent(file)}`;
}

export function readingLinkFileName(invitation) {
  return `${titleAsFileName(invitation.title)}, Sapiens reading link.txt`;
}
