// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { indexedPngOf } from "../assets/indexed-png.js";
import { MOST_LOGO_BYTES, problemWithLogo } from "../assets/logo.js";
import { COLOUR_COUNTS_TO_TRY, SIDES_TO_TRY_IN_PIXELS, firstLogoThatFits, rungsToTry } from "../assets/logo-ladder.js";
import { pngDataUrlOf } from "../assets/small-image.js";

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

function logoOf(mediaType, byteCount) {
  const bytes = new Uint8Array(byteCount);
  bytes.set(mediaType === "image/png" ? PNG_SIGNATURE : [0x52, 0x49, 0x46, 0x46, 0, 0, 0, 0, 0x57, 0x45, 0x42, 0x50]);
  return `data:${mediaType};base64,${Buffer.from(bytes).toString("base64")}`;
}

function writerOfPngs(byteCountAt) {
  const tried = [];
  const writeIndexedPng = async (side, mostColours) => {
    tried.push({ side, mostColours });
    return logoOf("image/png", byteCountAt(side, mostColours));
  };
  return { tried, writeIndexedPng };
}

test("a logo is tried with the most colours at every side, from the largest, before fewer colours are tried", () => {
  const rungs = rungsToTry();
  assert.deepEqual(rungs.slice(0, 5), [
    { side: 56, mostColours: 16 },
    { side: 48, mostColours: 16 },
    { side: 40, mostColours: 16 },
    { side: 32, mostColours: 16 },
    { side: 56, mostColours: 8 },
  ]);
  assert.deepEqual(rungs.at(-1), { side: 32, mostColours: 4 });
  assert.deepEqual([...new Set(rungs.map((rung) => rung.mostColours))], [16, 8, 4]);
});

test("the first indexed PNG within the limit is kept", async () => {
  const { tried, writeIndexedPng } = writerOfPngs((side, mostColours) => (side === 48 && mostColours === 8 ? MOST_LOGO_BYTES : MOST_LOGO_BYTES + 1));
  const logo = await firstLogoThatFits({ writeIndexedPng, writeWebp: null });
  assert.equal(logo, logoOf("image/png", MOST_LOGO_BYTES));
  assert.deepEqual(tried.at(-1), { side: 48, mostColours: 8 });
  assert.equal(tried.length, 6);
});

test("nothing is kept when no attempt fits", async () => {
  const { tried, writeIndexedPng } = writerOfPngs(() => MOST_LOGO_BYTES + 1);
  assert.equal(await firstLogoThatFits({ writeIndexedPng, writeWebp: null }), null);
  assert.equal(tried.length, rungsToTry().length);
});

test("a WebP is kept only where the browser writes one and it is smaller than the indexed PNG", async () => {
  const { writeIndexedPng } = writerOfPngs(() => 500);
  const smallWebp = await firstLogoThatFits({ writeIndexedPng, writeWebp: () => logoOf("image/webp", 300) });
  assert.equal(smallWebp, logoOf("image/webp", 300));
  const largeWebp = await firstLogoThatFits({ writeIndexedPng, writeWebp: () => logoOf("image/webp", 700) });
  assert.equal(largeWebp, logoOf("image/png", 500));
});

test("a WebP is tried at falling quality and the best quality that fits is the one compared", async () => {
  const { writeIndexedPng } = writerOfPngs(() => MOST_LOGO_BYTES + 1);
  const qualities = [];
  const logo = await firstLogoThatFits({
    writeIndexedPng,
    writeWebp: (side, quality) => {
      qualities.push(quality);
      return logoOf("image/webp", quality >= 0.8 ? MOST_LOGO_BYTES + 1 : Math.round(quality * 1000));
    },
  });
  assert.equal(logo, logoOf("image/webp", 700));
  assert.deepEqual(qualities.slice(0, 2), [0.9, 0.8]);
});

test("a WebP is tried once at each side, alongside the indexed PNG with the most colours", async () => {
  const { writeIndexedPng } = writerOfPngs(() => MOST_LOGO_BYTES + 1);
  const sides = [];
  const writeWebp = (side, quality) => {
    if (quality === 0.9) {
      sides.push(side);
    }
    return logoOf("image/webp", MOST_LOGO_BYTES + 1);
  };
  assert.equal(await firstLogoThatFits({ writeIndexedPng, writeWebp }), null);
  assert.deepEqual(sides, [56, 48, 40, 32]);
});

test("what a browser writes as a PNG when asked for a WebP is never kept as a WebP", async () => {
  const { writeIndexedPng } = writerOfPngs(() => 600);
  const logo = await firstLogoThatFits({ writeIndexedPng, writeWebp: () => logoOf("image/png", 100).replace("image/png", "image/webp") });
  assert.equal(logo, logoOf("image/png", 600));
});

test("the most colours at the smallest side always fit, even for noise in translucent colours", async () => {
  const side = Math.min(...SIDES_TO_TRY_IN_PIXELS);
  const mostColours = Math.max(...COLOUR_COUNTS_TO_TRY);
  const colours = Array.from({ length: mostColours }, (_, place) => ({ red: place * 16, green: 255 - place * 16, blue: place * 7, alpha: place * 16 }));
  let seed = 7;
  const indexOfPixel = Uint8Array.from({ length: side * side }, () => {
    seed = (seed * 1103515245 + 12345) % 2 ** 31;
    return Math.floor((seed / 2 ** 31) * mostColours);
  });
  const logo = pngDataUrlOf(await indexedPngOf({ width: side, height: side, colours, indexOfPixel }));
  assert.equal(problemWithLogo(logo), null);
});
