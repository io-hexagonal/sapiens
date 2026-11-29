// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { MOST_LOGO_BYTES, encodingsToTry, logoDataUrl, pngDataUrlOf, problemWithLogo, squareInTheMiddle } from "../assets/logo.js";

const PNG_OF_ONE_PIXEL = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";
const WEBP_OF_ONE_PIXEL = "UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==";
const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

function pngOfByteCount(count) {
  const bytes = new Uint8Array(count);
  bytes.set(PNG_SIGNATURE);
  return `data:image/png;base64,${Buffer.from(bytes).toString("base64")}`;
}

test("a PNG or a WebP written as a data URL in base64 is a logo", () => {
  assert.equal(problemWithLogo(`data:image/png;base64,${PNG_OF_ONE_PIXEL}`), null);
  assert.equal(problemWithLogo(`data:image/webp;base64,${WEBP_OF_ONE_PIXEL}`), null);
});

test("anything but a data URL in base64 is refused", () => {
  for (const value of [null, 7, "", "https://example.org/logo.png", `data:image/png,${PNG_OF_ONE_PIXEL}`, ` data:image/png;base64,${PNG_OF_ONE_PIXEL}`]) {
    assert.equal(problemWithLogo(value), "notADataUrl", String(value));
  }
});

test("only the two image types are allowed, written exactly", () => {
  for (const mediaType of ["image/svg+xml", "image/jpeg", "IMAGE/PNG", "image/png;charset=utf-8", ""]) {
    assert.equal(problemWithLogo(`data:${mediaType};base64,${PNG_OF_ONE_PIXEL}`), "mediaType", mediaType);
  }
});

test("base64 with a missing padding, a space, the URL alphabet or extra bits is refused", () => {
  for (const encoded of ["iVBORw0KGgo", "iVBORw0K Ggo=", "iVBORw0KGgo-_==", "%%%%", "Zh=="]) {
    assert.equal(problemWithLogo(`data:image/png;base64,${encoded}`), "base64", encoded);
  }
});

test("a logo may hold up to the most bytes and not one more", () => {
  assert.equal(problemWithLogo(pngOfByteCount(MOST_LOGO_BYTES)), null);
  assert.equal(problemWithLogo(pngOfByteCount(MOST_LOGO_BYTES + 1)), "tooLarge");
});

test("the bytes must be the kind of image the data URL names", () => {
  assert.equal(problemWithLogo(`data:image/webp;base64,${PNG_OF_ONE_PIXEL}`), "notTheImageItNames");
  assert.equal(problemWithLogo(`data:image/png;base64,${WEBP_OF_ONE_PIXEL}`), "notTheImageItNames");
  assert.equal(problemWithLogo("data:image/png;base64,"), "notTheImageItNames");
});

test("a refused logo is said as one problem of its field", () => {
  assert.deepEqual(logoDataUrl()("data:image/gif;base64,R0lGODlh", "invitation.logo"), [
    `invitation.logo must be a PNG or WebP image of at most ${MOST_LOGO_BYTES} bytes, written as a data: URL in base64.`,
  ]);
});

test("a logo is tried as a WebP at falling quality and then as a PNG, at 56 pixels first and smaller after", () => {
  const encodings = encodingsToTry();
  assert.deepEqual(encodings[0], { side: 56, mediaType: "image/webp", quality: 0.9 });
  assert.deepEqual(encodings.slice(0, 6).map((encoding) => encoding.mediaType), ["image/webp", "image/webp", "image/webp", "image/webp", "image/webp", "image/png"]);
  assert.deepEqual([...new Set(encodings.map((encoding) => encoding.side))], [56, 48, 40, 32]);
  assert.deepEqual(encodings.at(-1), { side: 32, mediaType: "image/png", quality: undefined });
});

test("PNG bytes are written as a logo data URL in standard base64 with its padding", () => {
  assert.equal(pngDataUrlOf(Buffer.from(PNG_OF_ONE_PIXEL, "base64")), `data:image/png;base64,${PNG_OF_ONE_PIXEL}`);
  for (const count of [8, 9, 10, 11]) {
    const bytes = Uint8Array.from({ length: count }, (_, place) => PNG_SIGNATURE[place] ?? 0xfb);
    assert.equal(pngDataUrlOf(bytes), `data:image/png;base64,${Buffer.from(bytes).toString("base64")}`);
    assert.equal(problemWithLogo(pngDataUrlOf(bytes)), null);
  }
});

test("the square kept of an image is the largest one in its middle", () => {
  assert.deepEqual(squareInTheMiddle(300, 100), { x: 100, y: 0, side: 100 });
  assert.deepEqual(squareInTheMiddle(100, 300), { x: 0, y: 100, side: 100 });
  assert.deepEqual(squareInTheMiddle(64, 64), { x: 0, y: 0, side: 64 });
});
