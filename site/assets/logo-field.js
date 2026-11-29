// SPDX-License-Identifier: AGPL-3.0-only
import { partsOf, showImageOrHide } from "./dom.js";
import { indexedPngOf } from "./indexed-png.js";
import { squareInTheMiddle } from "./logo.js";
import { firstLogoThatFits } from "./logo-ladder.js";
import { paletteOf } from "./palette.js";
import { pngDataUrlOf } from "./small-image.js";
import { sizeToDrawAnSvgAt } from "./svg-size.js";

const COULD_NOT_BE_READ = "This file could not be opened as an image. Choose a PNG, JPEG, WebP or SVG file.";
const COULD_NOT_BE_MADE_SMALL_ENOUGH =
  "This image could not be made small enough to travel in the link, so it was left out. A simpler logo, with fewer colours and less detail, will fit.";
const WEBP_DATA_URL_START = "data:image/webp;";
const SVG_MEDIA_TYPE = "image/svg+xml";

export function startLogoField(logoField) {
  const { answer, preview, file, remove, refusal } = partsOf(logoField);

  file.addEventListener("change", async () => {
    const [chosen] = file.files;
    file.value = "";
    if (chosen === undefined) {
      return;
    }
    const image = await imageFrom(chosen);
    if (image === null) {
      showRefusal(COULD_NOT_BE_READ);
      return;
    }
    const logo = await smallLogoOf(image);
    if (logo === null) {
      showRefusal(COULD_NOT_BE_MADE_SMALL_ENOUGH);
    } else {
      keep(logo);
    }
  });

  remove.addEventListener("click", () => {
    keep(null);
    file.focus();
  });

  function keep(logo) {
    answer.value = logo ?? "";
    showImageOrHide(preview, logo);
    remove.hidden = logo === null;
    refusal.hidden = true;
  }

  function showRefusal(words) {
    keep(null);
    refusal.textContent = words;
    refusal.hidden = false;
  }

  return { show: keep };
}

function smallLogoOf(image) {
  const squareOfSide = new Map();
  const squareDrawnAt = (side) => {
    if (!squareOfSide.has(side)) {
      squareOfSide.set(side, squareDrawnFrom(image, side));
    }
    return squareOfSide.get(side);
  };
  return firstLogoThatFits({
    writeIndexedPng: async (side, mostColours) => {
      const pixels = squareDrawnAt(side).getContext("2d").getImageData(0, 0, side, side).data;
      const { colours, indexOfPixel } = paletteOf(pixels, mostColours);
      return pngDataUrlOf(await indexedPngOf({ width: side, height: side, colours, indexOfPixel }));
    },
    writeWebp: canWriteWebp() ? (side, quality) => squareDrawnAt(side).toDataURL("image/webp", quality) : null,
  });
}

function canWriteWebp() {
  return canvasOfSide(1).toDataURL("image/webp").startsWith(WEBP_DATA_URL_START);
}

function squareDrawnFrom(image, side) {
  const canvas = canvasOfSide(side);
  const drawing = canvas.getContext("2d", { willReadFrequently: true });
  drawing.imageSmoothingQuality = "high";
  const square = squareInTheMiddle(image.naturalWidth, image.naturalHeight);
  drawing.drawImage(image, square.x, square.y, square.side, square.side, 0, 0, side, side);
  return canvas;
}

function canvasOfSide(side) {
  const canvas = document.createElement("canvas");
  canvas.width = side;
  canvas.height = side;
  return canvas;
}

async function imageFrom(file) {
  const address = file.type === SVG_MEDIA_TYPE ? await svgWithASizeOf(file) : await dataUrlOf(file);
  if (address === null) {
    return null;
  }
  const image = new Image();
  image.src = address;
  try {
    await image.decode();
  } catch {
    return null;
  }
  return image.naturalWidth > 0 && image.naturalHeight > 0 ? image : null;
}

async function svgWithASizeOf(file) {
  const svg = new DOMParser().parseFromString(await file.text(), SVG_MEDIA_TYPE).documentElement;
  if (svg.localName !== "svg") {
    return null;
  }
  const size = sizeToDrawAnSvgAt({ width: svg.getAttribute("width"), height: svg.getAttribute("height"), viewBox: svg.getAttribute("viewBox") });
  if (size !== null) {
    svg.setAttribute("width", String(size.width));
    svg.setAttribute("height", String(size.height));
  }
  return `data:${SVG_MEDIA_TYPE};charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(svg))}`;
}

function dataUrlOf(file) {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.addEventListener("load", () => resolve(reader.result));
    reader.addEventListener("error", () => resolve(null));
    reader.readAsDataURL(file);
  });
}
