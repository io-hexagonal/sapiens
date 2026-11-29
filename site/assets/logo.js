// SPDX-License-Identifier: AGPL-3.0-only
import { PNG, WEBP, problemWithSmallImage } from "./small-image.js";

export const MOST_LOGO_BYTES = 768;

const RULE_OF_A_LOGO = { mediaTypes: [PNG, WEBP], mostBytes: MOST_LOGO_BYTES };

export function logoDataUrl() {
  return (value, path) =>
    problemWithLogo(value) === null
      ? []
      : [`${path} must be a PNG or WebP image of at most ${MOST_LOGO_BYTES} bytes, written as a data: URL in base64.`];
}

export function problemWithLogo(value) {
  return problemWithSmallImage(value, RULE_OF_A_LOGO);
}

export function squareInTheMiddle(width, height) {
  const side = Math.min(width, height);
  return { x: (width - side) / 2, y: (height - side) / 2, side };
}
