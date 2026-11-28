// SPDX-License-Identifier: AGPL-3.0-only
import { partsOf, showImageOrHide } from "./dom.js";
import { encodingsToTry, problemWithLogo, squareInTheMiddle } from "./logo.js";

const COULD_NOT_BE_READ = "This file could not be opened as an image. Choose a PNG, JPEG, WebP or SVG file.";
const COULD_NOT_BE_MADE_SMALL_ENOUGH =
  "This image could not be made small enough to travel in the link, so it was left out. A simpler logo, with fewer colours and less detail, will fit.";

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
    const logo = smallLogoOf(image);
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
}

function smallLogoOf(image) {
  const canvasOfSide = new Map();
  for (const { side, mediaType, quality } of encodingsToTry()) {
    if (!canvasOfSide.has(side)) {
      canvasOfSide.set(side, squareDrawnFrom(image, side));
    }
    const written = canvasOfSide.get(side).toDataURL(mediaType, quality);
    if (written.startsWith(`data:${mediaType};`) && problemWithLogo(written) === null) {
      return written;
    }
  }
  return null;
}

function squareDrawnFrom(image, side) {
  const canvas = document.createElement("canvas");
  canvas.width = side;
  canvas.height = side;
  const drawing = canvas.getContext("2d");
  drawing.imageSmoothingQuality = "high";
  const square = squareInTheMiddle(image.naturalWidth, image.naturalHeight);
  drawing.drawImage(image, square.x, square.y, square.side, square.side, 0, 0, side, side);
  return canvas;
}

async function imageFrom(file) {
  const address = await dataUrlOf(file);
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

function dataUrlOf(file) {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.addEventListener("load", () => resolve(reader.result));
    reader.addEventListener("error", () => resolve(null));
    reader.readAsDataURL(file);
  });
}
