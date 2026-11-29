// SPDX-License-Identifier: AGPL-3.0-only
import { problemWithLogo } from "./logo.js";

export const SIDES_TO_TRY_IN_PIXELS = [56, 48, 40, 32];
export const COLOUR_COUNTS_TO_TRY = [16, 8, 4];
export const WEBP_QUALITIES_TO_TRY = [0.9, 0.8, 0.7, 0.6, 0.5];

export function rungsToTry() {
  return COLOUR_COUNTS_TO_TRY.flatMap((mostColours) => SIDES_TO_TRY_IN_PIXELS.map((side) => ({ side, mostColours })));
}

export async function firstLogoThatFits({ writeIndexedPng, writeWebp }) {
  const sidesTriedAsWebp = new Set();
  for (const { side, mostColours } of rungsToTry()) {
    const written = [await writeIndexedPng(side, mostColours)];
    if (writeWebp !== null && !sidesTriedAsWebp.has(side)) {
      sidesTriedAsWebp.add(side);
      written.push(firstWebpThatFits(writeWebp, side));
    }
    const fitting = written.filter((logo) => logo !== null && problemWithLogo(logo) === null);
    if (fitting.length > 0) {
      return fitting.reduce((smallest, logo) => (logo.length < smallest.length ? logo : smallest));
    }
  }
  return null;
}

function firstWebpThatFits(writeWebp, side) {
  for (const quality of WEBP_QUALITIES_TO_TRY) {
    const webp = writeWebp(side, quality);
    if (problemWithLogo(webp) === null) {
      return webp;
    }
  }
  return null;
}
