// SPDX-License-Identifier: AGPL-3.0-only
export const LONGEST_SIDE_OF_AN_SVG_WITHOUT_A_SIZE_IN_PIXELS = 512;

const RELATIVE_LENGTH = /%|^\s*(?:auto)?\s*$/;
const NUMBERS_OF_A_VIEW_BOX = 4;

export function sizeToDrawAnSvgAt({ width, height, viewBox }) {
  if (hasAbsoluteLength(width) && hasAbsoluteLength(height)) {
    return null;
  }
  const longest = LONGEST_SIDE_OF_AN_SVG_WITHOUT_A_SIZE_IN_PIXELS;
  const [, , boxWidth, boxHeight] = numbersOf(viewBox);
  if (!(boxWidth > 0 && boxHeight > 0)) {
    return { width: longest, height: longest };
  }
  const scale = longest / Math.max(boxWidth, boxHeight);
  return { width: Math.max(1, Math.round(boxWidth * scale)), height: Math.max(1, Math.round(boxHeight * scale)) };
}

function hasAbsoluteLength(length) {
  return typeof length === "string" && !RELATIVE_LENGTH.test(length);
}

function numbersOf(viewBox) {
  const numbers = (viewBox ?? "").trim().split(/[\s,]+/).map(Number);
  return numbers.length === NUMBERS_OF_A_VIEW_BOX && numbers.every(Number.isFinite) ? numbers : [];
}
