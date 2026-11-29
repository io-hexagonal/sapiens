// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { paletteOf } from "../assets/palette.js";

const RED = [255, 0, 0, 255];
const BLUE = [0, 0, 255, 255];
const CLEAR = [0, 0, 0, 0];

function pixelsOf(...colours) {
  return Uint8ClampedArray.from(colours.flat());
}

function gradientOf(count) {
  return pixelsOf(...Array.from({ length: count }, (_, place) => [place, 255 - place, (place * 7) % 256, 255]));
}

function colourOf(colour) {
  return [colour.red, colour.green, colour.blue, colour.alpha];
}

test("an image with fewer colours than allowed keeps each of its colours exactly", () => {
  const { colours, indexOfPixel } = paletteOf(pixelsOf(RED, BLUE, BLUE, RED), 16);
  assert.equal(colours.length, 2);
  assert.deepEqual(Array.from(indexOfPixel, (index) => colourOf(colours[index])), [RED, BLUE, BLUE, RED]);
});

test("an image with many colours is reduced to at most the colours allowed", () => {
  for (const mostColours of [16, 8, 4, 2]) {
    const { colours, indexOfPixel } = paletteOf(gradientOf(200), mostColours);
    assert.equal(colours.length, mostColours);
    assert.ok(indexOfPixel.every((index) => index < mostColours));
  }
});

test("every pixel is given the colour of the palette nearest to it", () => {
  const { colours, indexOfPixel } = paletteOf(pixelsOf(RED, [250, 0, 0, 255], BLUE, [0, 0, 245, 255]), 2);
  const [first, second, third, fourth] = Array.from(indexOfPixel, (index) => colourOf(colours[index]));
  assert.deepEqual(first, second);
  assert.deepEqual(third, fourth);
  assert.notDeepEqual(first, third);
});

test("transparent pixels share one fully transparent colour, which comes first", () => {
  const { colours, indexOfPixel } = paletteOf(pixelsOf(CLEAR, RED, [10, 200, 30, 3], BLUE), 16);
  assert.deepEqual(colourOf(colours[0]), CLEAR);
  assert.equal(indexOfPixel[0], 0);
  assert.equal(indexOfPixel[2], 0);
  assert.notEqual(indexOfPixel[1], 0);
  assert.notEqual(indexOfPixel[3], 0);
});

test("the transparent colour counts towards the colours allowed", () => {
  const pixels = pixelsOf(CLEAR, ...Array.from({ length: 50 }, (_, place) => [place * 5, 0, 0, 255]));
  assert.equal(paletteOf(pixels, 4).colours.length, 4);
});

test("a partly transparent edge keeps its alpha, and translucent colours come before opaque ones", () => {
  const { colours } = paletteOf(pixelsOf(RED, [255, 0, 0, 128], CLEAR), 16);
  assert.deepEqual(colours.map((colour) => colour.alpha), [0, 128, 255]);
});

test("large areas of colour keep their colours before a few pixels of other colours do", () => {
  const areas = [[220, 30, 30, 255], [200, 60, 40, 255], [30, 160, 40, 255], [250, 210, 20, 255]];
  const fewGreys = Array.from({ length: 4 }, (_, place) => [place * 80, place * 80, place * 80, 255]);
  const pixels = pixelsOf(...areas.flatMap((colour) => Array.from({ length: 100 }, () => colour)), ...fewGreys);
  const { colours } = paletteOf(pixels, areas.length);
  for (const area of areas) {
    const distance = Math.min(...colours.map((colour) => Math.hypot(...colourOf(colour).map((value, channel) => value - area[channel]))));
    assert.ok(distance < 8, `${area} is kept as one of ${JSON.stringify(colours)}`);
  }
});

test("the same pixels always give the same palette", () => {
  assert.deepEqual(paletteOf(gradientOf(300), 8), paletteOf(gradientOf(300), 8));
});

test("an image that is wholly transparent is one transparent colour", () => {
  const { colours, indexOfPixel } = paletteOf(pixelsOf(CLEAR, CLEAR), 16);
  assert.deepEqual(colours.map(colourOf), [CLEAR]);
  assert.deepEqual([...indexOfPixel], [0, 0]);
});
