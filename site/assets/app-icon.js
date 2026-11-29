// SPDX-License-Identifier: AGPL-3.0-only
import { PNG, problemWithSmallImage } from "./small-image.js";

export const MOST_ICON_BYTES = 8192;

const RULE_OF_AN_ICON = { mediaTypes: [PNG], mostBytes: MOST_ICON_BYTES };

export function iconDataUrl() {
  return (value, path) =>
    problemWithIcon(value) === null ? [] : [`${path} must be a PNG image of at most ${MOST_ICON_BYTES} bytes, written as a data: URL in base64.`];
}

export function problemWithIcon(value) {
  return problemWithSmallImage(value, RULE_OF_AN_ICON);
}
