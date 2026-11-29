// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import { inflateSync } from "node:zlib";
import { bitDepthFor, crc32Of, indexedPngOf } from "../assets/indexed-png.js";

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const COLOURS = [
  { red: 0, green: 0, blue: 0, alpha: 0 },
  { red: 200, green: 30, blue: 40, alpha: 255 },
  { red: 10, green: 90, blue: 220, alpha: 255 },
];

function chunksOf(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const chunks = [];
  for (let place = PNG_SIGNATURE.length; place < bytes.length; ) {
    const length = view.getUint32(place);
    const type = new TextDecoder().decode(bytes.subarray(place + 4, place + 8));
    const data = bytes.subarray(place + 8, place + 8 + length);
    const crc = view.getUint32(place + 8 + length);
    chunks.push({ type, data, crc, crcOfContent: crc32Of(bytes.subarray(place + 4, place + 8 + length)) });
    place += 12 + length;
  }
  return chunks;
}

function indicesOf(scanlines, width, height, bitDepth) {
  const bytesPerRow = 1 + Math.ceil((width * bitDepth) / 8);
  const indices = [];
  for (let row = 0; row < height; row += 1) {
    assert.equal(scanlines[row * bytesPerRow], 0);
    for (let column = 0; column < width; column += 1) {
      const bit = column * bitDepth;
      const byte = scanlines[row * bytesPerRow + 1 + Math.floor(bit / 8)];
      indices.push((byte >> (8 - bitDepth - (bit % 8))) & (2 ** bitDepth - 1));
    }
  }
  return indices;
}

test("the CRC is the one PNG uses", () => {
  assert.equal(crc32Of(new TextEncoder().encode("IEND")), 0xae426082);
  assert.equal(crc32Of(new TextEncoder().encode("123456789")), 0xcbf43926);
});

test("the bit depth is the smallest that holds every colour", () => {
  assert.deepEqual([1, 2, 3, 4, 5, 16, 17, 256].map(bitDepthFor), [1, 1, 2, 2, 4, 4, 8, 8]);
});

test("an indexed PNG starts with the signature and holds its chunks in order, each with its CRC", async () => {
  const bytes = await indexedPngOf({ width: 3, height: 2, colours: COLOURS, indexOfPixel: Uint8Array.of(0, 1, 2, 2, 1, 0) });
  assert.deepEqual([...bytes.subarray(0, 8)], PNG_SIGNATURE);
  const chunks = chunksOf(bytes);
  assert.deepEqual(chunks.map((chunk) => chunk.type), ["IHDR", "PLTE", "tRNS", "IDAT", "IEND"]);
  for (const chunk of chunks) {
    assert.equal(chunk.crc, chunk.crcOfContent, chunk.type);
  }
});

test("an indexed PNG decodes back to its size, palette, transparency and pixels", async () => {
  const width = 5;
  const height = 3;
  const indexOfPixel = Uint8Array.from({ length: width * height }, (_, place) => place % COLOURS.length);
  const chunks = chunksOf(await indexedPngOf({ width, height, colours: COLOURS, indexOfPixel }));
  const header = chunks.find((chunk) => chunk.type === "IHDR").data;
  const view = new DataView(header.buffer, header.byteOffset);
  assert.deepEqual([view.getUint32(0), view.getUint32(4), ...header.subarray(8)], [width, height, 2, 3, 0, 0, 0]);
  assert.deepEqual([...chunks.find((chunk) => chunk.type === "PLTE").data], [0, 0, 0, 200, 30, 40, 10, 90, 220]);
  assert.deepEqual([...chunks.find((chunk) => chunk.type === "tRNS").data], [0]);
  const scanlines = inflateSync(chunks.find((chunk) => chunk.type === "IDAT").data);
  assert.deepEqual(indicesOf(scanlines, width, height, 2), [...indexOfPixel]);
});

test("a palette of sixteen colours is written four bits to a pixel", async () => {
  const colours = Array.from({ length: 16 }, (_, place) => ({ red: place * 16, green: 0, blue: 0, alpha: 255 }));
  const indexOfPixel = Uint8Array.from({ length: 56 * 56 }, (_, place) => (place * 5) % 16);
  const chunks = chunksOf(await indexedPngOf({ width: 56, height: 56, colours, indexOfPixel }));
  assert.equal(chunks[0].data[8], 4);
  assert.equal(chunks.find((chunk) => chunk.type === "PLTE").data.length, 48);
  assert.deepEqual(indicesOf(inflateSync(chunks.find((chunk) => chunk.type === "IDAT").data), 56, 56, 4), [...indexOfPixel]);
});

test("an opaque image has no transparency chunk", async () => {
  const chunks = chunksOf(await indexedPngOf({ width: 2, height: 1, colours: COLOURS.slice(1), indexOfPixel: Uint8Array.of(0, 1) }));
  assert.ok(!chunks.some((chunk) => chunk.type === "tRNS"));
});
