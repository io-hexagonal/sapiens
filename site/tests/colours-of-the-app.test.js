// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const PALETTE_OF_THE_APP = readFileSync(new URL("../../apps/macos/Sapiens/UI/Design/Palette.swift", import.meta.url), "utf8");
const STYLESHEET = readFileSync(new URL("../assets/sapiens.css", import.meta.url), "utf8");

function channelsOfTheApp(name) {
  const colour = PALETTE_OF_THE_APP.match(new RegExp(`static let ${name} = Color\\(\\.sRGB, red: (\\w+) / 255, green: (\\w+) / 255, blue: (\\w+) / 255\\)(?:\\.opacity\\((\\w+)\\))?$`, "m"));
  assert.ok(colour, `Palette.swift no longer writes ${name} as this test reads it`);
  const [, red, green, blue, share] = colour;
  return { channels: [red, green, blue].map(Number), share: share === undefined ? undefined : shareOfTheApp(share) };
}

function shareOfTheApp(name) {
  const share = PALETTE_OF_THE_APP.match(new RegExp(`private static let ${name} = ([\\d.]+)$`, "m"));
  assert.ok(share, `Palette.swift no longer writes ${name} as this test reads it`);
  return Number(share[1]);
}

function shareOfMarbleInTheApp(name) {
  const style = PALETTE_OF_THE_APP.match(new RegExp(`static let ${name} = MarbleOnGlass\\(share: (\\w+),`));
  assert.ok(style, `Palette.swift no longer writes ${name} as this test reads it`);
  return shareOfTheApp(style[1]);
}

function colourOfTheSite(property) {
  const value = STYLESHEET.match(new RegExp(`^  ${property}: ([^;]+);$`, "m"));
  assert.ok(value, `sapiens.css no longer holds ${property}`);
  const hex = value[1].match(/^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/);
  if (hex) return { channels: hex.slice(1).map((pair) => parseInt(pair, 16)), share: undefined };
  const rgba = value[1].match(/^rgba\((\d+), (\d+), (\d+), ([\d.]+)\)$/);
  assert.ok(rgba, `sapiens.css no longer writes ${property} as this test reads it: ${value[1]}`);
  return { channels: rgba.slice(1, 4).map(Number), share: Number(rgba[4]) };
}

const marble = channelsOfTheApp("marble").channels;

test("the solid colours the app and the site both hold are the same colours", () => {
  assert.deepEqual(colourOfTheSite("--marble"), channelsOfTheApp("marble"));
  assert.deepEqual(colourOfTheSite("--on-glass"), channelsOfTheApp("marble"));
  assert.deepEqual(colourOfTheSite("--ember"), channelsOfTheApp("ember"));
  assert.deepEqual(colourOfTheSite("--ink-on-marble-button"), channelsOfTheApp("onMarble"));
});

test("the glass is filled alike in the app and on the site", () => {
  assert.deepEqual(colourOfTheSite("--glass"), channelsOfTheApp("glassFill"));
  assert.deepEqual(colourOfTheSite("--glass-deep"), channelsOfTheApp("deepGlassFill"));
});

test("text and lines on glass take the same share of marble in the app and on the site", () => {
  assert.deepEqual(colourOfTheSite("--on-glass-2"), { channels: marble, share: shareOfMarbleInTheApp("onGlassSecondary") });
  assert.deepEqual(colourOfTheSite("--on-glass-3"), { channels: marble, share: shareOfMarbleInTheApp("onGlassTertiary") });
  assert.deepEqual(colourOfTheSite("--glass-line"), { channels: marble, share: shareOfMarbleInTheApp("glassLine") });
});
