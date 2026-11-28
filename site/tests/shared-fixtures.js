// SPDX-License-Identifier: AGPL-3.0-only
import { readFileSync } from "node:fs";

const FORMAT_FIXTURES_SHARED_WITH_THE_CORE = new URL("../../core/fixtures/formats/", import.meta.url);
const WORDING_FIXTURES_SHARED_WITH_THE_APP = new URL("../../core/fixtures/wording/", import.meta.url);

export function sharedFormatFixture(fileName) {
  return JSON.parse(readFileSync(new URL(fileName, FORMAT_FIXTURES_SHARED_WITH_THE_CORE), "utf8"));
}

export function sharedWordingFixture(fileName) {
  return JSON.parse(readFileSync(new URL(fileName, WORDING_FIXTURES_SHARED_WITH_THE_APP), "utf8"));
}

export function documentOfCase({ set = {}, remove = [] }, asSpecified) {
  const document = structuredClone(asSpecified);
  for (const [pointer, value] of Object.entries(set)) {
    const { holder, field } = placeIn(document, pointer);
    holder[field] = value;
  }
  for (const pointer of remove) {
    const { holder, field } = placeIn(document, pointer);
    if (!Object.hasOwn(holder, field)) {
      throw new Error(`There is no ${pointer} to remove.`);
    }
    delete holder[field];
  }
  return document;
}

function placeIn(document, pointer) {
  const fields = pointer.split("/").slice(1);
  const holder = fields.slice(0, -1).reduce((value, field) => value[field], document);
  return { holder, field: fields.at(-1) };
}
