// SPDX-License-Identifier: AGPL-3.0-only
const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const COLOUR_TYPE_OF_AN_INDEXED_IMAGE = 3;
const NO_FILTER = 0;
const BITS_PER_BYTE = 8;
const OPAQUE = 255;
const BIT_DEPTHS_FROM_SMALLEST = [1, 2, 4, 8];
const CRC_POLYNOMIAL = 0xedb88320;
const CRC_TABLE = Array.from({ length: 256 }, (_, byte) => {
  let crc = byte;
  for (let bit = 0; bit < BITS_PER_BYTE; bit += 1) {
    crc = crc & 1 ? CRC_POLYNOMIAL ^ (crc >>> 1) : crc >>> 1;
  }
  return crc >>> 0;
});

export function bitDepthFor(colourCount) {
  return BIT_DEPTHS_FROM_SMALLEST.find((depth) => colourCount <= 2 ** depth) ?? null;
}

export async function indexedPngOf({ width, height, colours, indexOfPixel }) {
  const bitDepth = bitDepthFor(colours.length);
  const chunks = [
    chunk("IHDR", [...uint32(width), ...uint32(height), bitDepth, COLOUR_TYPE_OF_AN_INDEXED_IMAGE, 0, 0, 0]),
    chunk("PLTE", colours.flatMap(({ red, green, blue }) => [red, green, blue])),
  ];
  const alphas = colours.map(({ alpha }) => alpha);
  const lastTranslucent = alphas.findLastIndex((alpha) => alpha < OPAQUE);
  if (lastTranslucent >= 0) {
    chunks.push(chunk("tRNS", alphas.slice(0, lastTranslucent + 1)));
  }
  chunks.push(chunk("IDAT", [...(await deflated(scanlinesOf(width, height, bitDepth, indexOfPixel)))]));
  chunks.push(chunk("IEND", []));
  return Uint8Array.from([...PNG_SIGNATURE, ...chunks.flat()]);
}

export function crc32Of(bytes) {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc = CRC_TABLE[(crc ^ byte) & 0xff] ^ (crc >>> BITS_PER_BYTE);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function scanlinesOf(width, height, bitDepth, indexOfPixel) {
  const bytesPerRow = 1 + Math.ceil((width * bitDepth) / BITS_PER_BYTE);
  const pixelsPerByte = BITS_PER_BYTE / bitDepth;
  const scanlines = new Uint8Array(bytesPerRow * height);
  for (let row = 0; row < height; row += 1) {
    scanlines[row * bytesPerRow] = NO_FILTER;
    for (let column = 0; column < width; column += 1) {
      const shift = BITS_PER_BYTE - bitDepth * ((column % pixelsPerByte) + 1);
      scanlines[row * bytesPerRow + 1 + Math.floor(column / pixelsPerByte)] |= indexOfPixel[row * width + column] << shift;
    }
  }
  return scanlines;
}

async function deflated(bytes) {
  const stream = new Blob([bytes]).stream().pipeThrough(new CompressionStream("deflate"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

function chunk(type, data) {
  const typeAndData = [...new TextEncoder().encode(type), ...data];
  return [...uint32(data.length), ...typeAndData, ...uint32(crc32Of(typeAndData))];
}

function uint32(value) {
  return [value >>> 24, (value >>> 16) & 0xff, (value >>> 8) & 0xff, value & 0xff];
}
