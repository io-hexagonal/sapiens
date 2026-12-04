// SPDX-License-Identifier: AGPL-3.0-only
export const LISTED_AI_TOOLS = Object.freeze({
  claude: Object.freeze({ name: "Claude", service: "Anthropic" }),
});

export function listedAiTool(nameOfTheApp) {
  return Object.hasOwn(LISTED_AI_TOOLS, nameOfTheApp) ? LISTED_AI_TOOLS[nameOfTheApp] : null;
}

export function nameAsShown(nameOfTheApp) {
  return listedAiTool(nameOfTheApp)?.name ?? nameOfTheApp;
}
