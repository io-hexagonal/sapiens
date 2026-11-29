// SPDX-License-Identifier: AGPL-3.0-only
const LISTED_AI_PROGRAMS = Object.freeze({
  claude: Object.freeze({ name: "Claude", service: "Anthropic" }),
});

export function listedAiProgram(nameOfTheProgram) {
  return Object.hasOwn(LISTED_AI_PROGRAMS, nameOfTheProgram) ? LISTED_AI_PROGRAMS[nameOfTheProgram] : null;
}

export function nameAsShown(nameOfTheProgram) {
  return listedAiProgram(nameOfTheProgram)?.name ?? nameOfTheProgram;
}
