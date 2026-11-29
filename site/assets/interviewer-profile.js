// SPDX-License-Identifier: AGPL-3.0-only
import { OBSERVATION_LEVELS } from "./observation.js";
import { POLICIES } from "./policy.js";

const ANSWERS_OF_A_PROFILE = ["interviewer", "company", "email", "logo", "minutes", "policy", "level"];
const MOST_CHARACTERS_OF_AN_ANSWER_KEPT = 2048;
const ANSWERS_WITH_FEW_CHOICES = Object.freeze({ policy: POLICIES, level: OBSERVATION_LEVELS });

export function profileFromAnswers(answers) {
  const profile = {};
  for (const name of ANSWERS_OF_A_PROFILE) {
    const answer = answers[name];
    if (isAnAnswerToKeep(name, answer)) {
      profile[name] = answer;
    }
  }
  return profile;
}

export function profileAsText(profile) {
  return JSON.stringify(profileFromAnswers(profile));
}

export function profileFromText(text) {
  if (typeof text !== "string") {
    return null;
  }
  try {
    const kept = JSON.parse(text);
    return kept !== null && typeof kept === "object" && !Array.isArray(kept) ? profileFromAnswers(kept) : null;
  } catch (problem) {
    if (problem instanceof SyntaxError) {
      return null;
    }
    throw problem;
  }
}

function isAnAnswerToKeep(name, answer) {
  if (typeof answer !== "string" || answer === "" || answer.length > MOST_CHARACTERS_OF_AN_ANSWER_KEPT) {
    return false;
  }
  return !Object.hasOwn(ANSWERS_WITH_FEW_CHOICES, name) || ANSWERS_WITH_FEW_CHOICES[name].includes(answer);
}
