// SPDX-License-Identifier: AGPL-3.0-only
const LISTED_AI_TOOLS = Object.freeze({
  claude: Object.freeze({ name: "Claude", service: "Anthropic" }),
});

export function listedAiTool(nameOfTheProgram) {
  return Object.hasOwn(LISTED_AI_TOOLS, nameOfTheProgram) ? LISTED_AI_TOOLS[nameOfTheProgram] : null;
}

export function nameAsShown(nameOfTheProgram) {
  return listedAiTool(nameOfTheProgram)?.name ?? nameOfTheProgram;
}
