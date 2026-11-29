// SPDX-License-Identifier: AGPL-3.0-only
import { monogramOf } from "./monogram.js";

export const FOLDER_OF_THE_MARKS = "service-marks";

export const MARK_FILE_OF_SERVICE = Object.freeze({
  OpenAI: "openai.svg",
  Anthropic: "anthropic.svg",
  "GitHub Copilot": "github-copilot.svg",
  Mistral: "mistral.svg",
  DeepSeek: "deepseek.svg",
  Perplexity: "perplexity.svg",
  Deepgram: "deepgram.svg",
  "Hugging Face": "hugging-face.svg",
});

export function markOfService(name) {
  const file = Object.hasOwn(MARK_FILE_OF_SERVICE, name) ? `${FOLDER_OF_THE_MARKS}/${MARK_FILE_OF_SERVICE[name]}` : null;
  return { name, file, monogram: monogramOf(name) };
}

export function servicesInWords(names) {
  return names.join(", ");
}
