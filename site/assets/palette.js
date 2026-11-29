// SPDX-License-Identifier: AGPL-3.0-only
const CHANNELS_OF_A_PIXEL = 4;
const PLACE_OF_ALPHA = 3;
const LEAST_ALPHA_THAT_IS_SEEN = 16;
const OPAQUE = 255;
const TRANSPARENT = { red: 0, green: 0, blue: 0, alpha: 0 };

export function paletteOf(pixels, mostColours) {
  const pixelCount = pixels.length / CHANNELS_OF_A_PIXEL;
  const seen = [];
  for (let pixel = 0; pixel < pixelCount; pixel += 1) {
    if (pixels[pixel * CHANNELS_OF_A_PIXEL + PLACE_OF_ALPHA] >= LEAST_ALPHA_THAT_IS_SEEN) {
      seen.push(pixel);
    }
  }
  const hasTransparency = seen.length < pixelCount;
  const coloursSeen = boxesCutFrom(pixels, seen, mostColours - (hasTransparency ? 1 : 0)).map((box) => meanColourOf(pixels, box));
  const colours = [...(hasTransparency ? [TRANSPARENT] : []), ...coloursSeen.toSorted((one, other) => one.alpha - other.alpha)];
  const firstColourSeen = hasTransparency ? 1 : 0;
  const indexOfPixel = new Uint8Array(pixelCount);
  for (const pixel of seen) {
    indexOfPixel[pixel] = firstColourSeen + nearestColourTo(pixels, pixel, colours.slice(firstColourSeen));
  }
  return { colours, indexOfPixel };
}

function boxesCutFrom(pixels, seen, mostBoxes) {
  const boxes = seen.length === 0 ? [] : [seen];
  while (boxes.length < mostBoxes) {
    const boxToCut = boxToCutOf(pixels, boxes);
    if (boxToCut === null) {
      break;
    }
    const { place, channel } = boxToCut;
    const sorted = boxes[place].toSorted((one, other) => valueOf(pixels, one, channel) - valueOf(pixels, other, channel));
    const cut = placeOfTheCutNearestTheMiddle(pixels, sorted, channel);
    boxes.splice(place, 1, sorted.slice(0, cut), sorted.slice(cut));
  }
  return boxes;
}

function boxToCutOf(pixels, boxes) {
  let boxToCut = null;
  boxes.forEach((box, place) => {
    for (let channel = 0; channel < CHANNELS_OF_A_PIXEL; channel += 1) {
      const range = rangeOf(pixels, box, channel);
      const rangeWeightedByPixels = range * Math.sqrt(box.length);
      if (range > 0 && (boxToCut === null || rangeWeightedByPixels > boxToCut.rangeWeightedByPixels)) {
        boxToCut = { place, channel, rangeWeightedByPixels };
      }
    }
  });
  return boxToCut;
}

function rangeOf(pixels, box, channel) {
  let least = OPAQUE;
  let most = 0;
  for (const pixel of box) {
    const value = valueOf(pixels, pixel, channel);
    least = Math.min(least, value);
    most = Math.max(most, value);
  }
  return most - least;
}

function placeOfTheCutNearestTheMiddle(pixels, sorted, channel) {
  const middle = Math.floor(sorted.length / 2);
  const changesBefore = (place) => valueOf(pixels, sorted[place - 1], channel) !== valueOf(pixels, sorted[place], channel);
  for (let distance = 0; distance < sorted.length; distance += 1) {
    for (const place of [middle - distance, middle + distance]) {
      if (place > 0 && place < sorted.length && changesBefore(place)) {
        return place;
      }
    }
  }
  return middle;
}

function meanColourOf(pixels, box) {
  const sums = [0, 0, 0, 0];
  for (const pixel of box) {
    for (let channel = 0; channel < CHANNELS_OF_A_PIXEL; channel += 1) {
      sums[channel] += valueOf(pixels, pixel, channel);
    }
  }
  const [red, green, blue, alpha] = sums.map((sum) => Math.round(sum / box.length));
  return { red, green, blue, alpha };
}

function nearestColourTo(pixels, pixel, colours) {
  let nearest = 0;
  let nearestDistance = Infinity;
  colours.forEach((colour, place) => {
    const distance = [colour.red, colour.green, colour.blue, colour.alpha].reduce(
      (sum, value, channel) => sum + (value - valueOf(pixels, pixel, channel)) ** 2,
      0,
    );
    if (distance < nearestDistance) {
      nearest = place;
      nearestDistance = distance;
    }
  });
  return nearest;
}

function valueOf(pixels, pixel, channel) {
  return pixels[pixel * CHANNELS_OF_A_PIXEL + channel];
}
