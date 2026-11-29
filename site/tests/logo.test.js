// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { MOST_LOGO_BYTES, logoDataUrl, problemWithLogo, squareInTheMiddle } from "../assets/logo.js";
import { PNG_OF_ONE_PIXEL, WEBP_OF_ONE_PIXEL, pngOfByteCount } from "./small-images.js";

test("a PNG or a WebP written as a data URL in base64 is a logo", () => {
  assert.equal(problemWithLogo(`data:image/png;base64,${PNG_OF_ONE_PIXEL}`), null);
  assert.equal(problemWithLogo(`data:image/webp;base64,${WEBP_OF_ONE_PIXEL}`), null);
});

test("an image of another type is not a logo", () => {
  for (const mediaType of ["image/svg+xml", "image/jpeg", "image/gif"]) {
    assert.equal(problemWithLogo(`data:${mediaType};base64,${PNG_OF_ONE_PIXEL}`), "mediaType", mediaType);
  }
});

test("a logo may hold up to the most bytes and not one more", () => {
  assert.equal(problemWithLogo(pngOfByteCount(MOST_LOGO_BYTES)), null);
  assert.equal(problemWithLogo(pngOfByteCount(MOST_LOGO_BYTES + 1)), "tooLarge");
});

test("a refused logo is said as one problem of its field", () => {
  assert.deepEqual(logoDataUrl()("data:image/gif;base64,R0lGODlh", "invitation.logo"), [
    `invitation.logo must be a PNG or WebP image of at most ${MOST_LOGO_BYTES} bytes, written as a data: URL in base64.`,
  ]);
});

test("the square kept of an image is the largest one in its middle", () => {
  assert.deepEqual(squareInTheMiddle(300, 100), { x: 100, y: 0, side: 100 });
  assert.deepEqual(squareInTheMiddle(100, 300), { x: 0, y: 100, side: 100 });
  assert.deepEqual(squareInTheMiddle(64, 64), { x: 0, y: 0, side: 64 });
});
