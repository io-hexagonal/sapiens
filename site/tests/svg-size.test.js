// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { LONGEST_SIDE_OF_AN_SVG_WITHOUT_A_SIZE_IN_PIXELS, sizeToDrawAnSvgAt } from "../assets/svg-size.js";

const LONGEST = LONGEST_SIDE_OF_AN_SVG_WITHOUT_A_SIZE_IN_PIXELS;

test("an SVG with its own width and height is drawn at its own size", () => {
  assert.equal(sizeToDrawAnSvgAt({ width: "120", height: "40", viewBox: "0 0 12 4" }), null);
  assert.equal(sizeToDrawAnSvgAt({ width: "2in", height: "1in", viewBox: null }), null);
});

test("an SVG with only a viewBox is drawn at the default size, in the shape of its viewBox", () => {
  assert.deepEqual(sizeToDrawAnSvgAt({ width: null, height: null, viewBox: "0 0 100 100" }), { width: LONGEST, height: LONGEST });
  assert.deepEqual(sizeToDrawAnSvgAt({ width: null, height: null, viewBox: "-10,-10 200 100" }), { width: LONGEST, height: LONGEST / 2 });
  assert.deepEqual(sizeToDrawAnSvgAt({ width: null, height: null, viewBox: "0 0 30 300" }), { width: Math.round(LONGEST / 10), height: LONGEST });
});

test("a width or height in percent, or missing, gives the SVG no size of its own", () => {
  assert.deepEqual(sizeToDrawAnSvgAt({ width: "100%", height: "100%", viewBox: "0 0 50 25" }), { width: LONGEST, height: LONGEST / 2 });
  assert.deepEqual(sizeToDrawAnSvgAt({ width: "64", height: null, viewBox: "0 0 50 50" }), { width: LONGEST, height: LONGEST });
  assert.deepEqual(sizeToDrawAnSvgAt({ width: "auto", height: "", viewBox: "0 0 50 50" }), { width: LONGEST, height: LONGEST });
});

test("an SVG with neither a size nor a usable viewBox is drawn as a square of the default size", () => {
  for (const viewBox of [null, "", "0 0 0 10", "0 0 a b", "0 0 10"]) {
    assert.deepEqual(sizeToDrawAnSvgAt({ width: null, height: null, viewBox }), { width: LONGEST, height: LONGEST }, String(viewBox));
  }
});
