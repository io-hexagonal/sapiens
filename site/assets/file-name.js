// SPDX-License-Identifier: AGPL-3.0-only
const CHARACTERS_A_FILE_NAME_CANNOT_HOLD = /[\\/:*?"<>|\u0000-\u001f]/g;
const NAME_OF_A_FILE_WITH_NO_TITLE_LEFT = "Interview";

export function titleAsFileName(title) {
  return title.replace(CHARACTERS_A_FILE_NAME_CANNOT_HOLD, " ").trim() || NAME_OF_A_FILE_WITH_NO_TITLE_LEFT;
}
