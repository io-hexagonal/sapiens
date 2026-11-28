// SPDX-License-Identifier: AGPL-3.0-only
import { readdirSync, readFileSync } from "node:fs";

const SITE = new URL("../", import.meta.url);
const FOLDER_OF_THE_TESTS = "tests";

export function publishedFilesEndingIn(ending) {
  return readdirSync(SITE, { recursive: true })
    .map((path) => path.replaceAll("\\", "/"))
    .filter((path) => path.endsWith(ending) && !path.startsWith(`${FOLDER_OF_THE_TESTS}/`))
    .sort()
    .map((path) => ({ path, text: readFileSync(new URL(path, SITE), "utf8") }));
}
