// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { PNG, WEBP, pngDataUrlOf, problemWithSmallImage } from "../assets/small-image.js";
import { PNG_OF_ONE_PIXEL, PNG_SIGNATURE, WEBP_OF_ONE_PIXEL, pngOfByteCount } from "./small-images.js";

const PICTURE = { mediaTypes: [PNG, WEBP], mostBytes: 100 };
const STAMP = { mediaTypes: [PNG], mostBytes: 100 };

test("an image of a type the rule allows, written as a data URL in base64, passes", () => {
  assert.equal(problemWithSmallImage(`data:image/png;base64,${PNG_OF_ONE_PIXEL}`, PICTURE), null);
  assert.equal(problemWithSmallImage(`data:image/webp;base64,${WEBP_OF_ONE_PIXEL}`, PICTURE), null);
});

test("anything but a data URL in base64 is refused", () => {
  for (const value of [null, 7, "", "https://example.org/logo.png", `data:image/png,${PNG_OF_ONE_PIXEL}`, ` data:image/png;base64,${PNG_OF_ONE_PIXEL}`]) {
    assert.equal(problemWithSmallImage(value, PICTURE), "notADataUrl", String(value));
  }
});

test("only the types of the rule are allowed, written exactly", () => {
  for (const mediaType of ["image/svg+xml", "image/jpeg", "IMAGE/PNG", "image/png;charset=utf-8", ""]) {
    assert.equal(problemWithSmallImage(`data:${mediaType};base64,${PNG_OF_ONE_PIXEL}`, PICTURE), "mediaType", mediaType);
  }
  assert.equal(problemWithSmallImage(`data:image/webp;base64,${WEBP_OF_ONE_PIXEL}`, STAMP), "mediaType");
});

test("base64 with a missing padding, a space, the URL alphabet or extra bits is refused", () => {
  for (const encoded of ["iVBORw0KGgo", "iVBORw0K Ggo=", "iVBORw0KGgo-_==", "%%%%", "Zh=="]) {
    assert.equal(problemWithSmallImage(`data:image/png;base64,${encoded}`, PICTURE), "base64", encoded);
  }
});

test("an image may hold up to the most bytes of its rule and not one more", () => {
  assert.equal(problemWithSmallImage(pngOfByteCount(100), PICTURE), null);
  assert.equal(problemWithSmallImage(pngOfByteCount(101), PICTURE), "tooLarge");
});

test("the bytes must be the kind of image the data URL names", () => {
  assert.equal(problemWithSmallImage(`data:image/webp;base64,${PNG_OF_ONE_PIXEL}`, PICTURE), "notTheImageItNames");
  assert.equal(problemWithSmallImage(`data:image/png;base64,${WEBP_OF_ONE_PIXEL}`, PICTURE), "notTheImageItNames");
  assert.equal(problemWithSmallImage("data:image/png;base64,", PICTURE), "notTheImageItNames");
});

test("PNG bytes are written as a data URL in standard base64 with its padding", () => {
  assert.equal(pngDataUrlOf(Buffer.from(PNG_OF_ONE_PIXEL, "base64")), `data:image/png;base64,${PNG_OF_ONE_PIXEL}`);
  for (const count of [8, 9, 10, 11]) {
    const bytes = Uint8Array.from({ length: count }, (_, place) => PNG_SIGNATURE[place] ?? 0xfb);
    assert.equal(pngDataUrlOf(bytes), `data:image/png;base64,${Buffer.from(bytes).toString("base64")}`);
    assert.equal(problemWithSmallImage(pngDataUrlOf(bytes), STAMP), null);
  }
});
