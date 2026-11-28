// SPDX-License-Identifier: AGPL-3.0-only
export const POLICIES = ["notAllowed", "allowedIfDisclosed", "allowed"];

const POLICY_IN_WORDS = {
  notAllowed: "AI tools are not allowed.",
  allowedIfDisclosed: "AI tools are allowed if they are disclosed.",
  allowed: "AI tools are allowed.",
};

const POLICIES_THAT_ALLOW_AI_USE_IN_VIEW = ["allowedIfDisclosed", "allowed"];

export function policyInWords(policy) {
  return POLICY_IN_WORDS[policy];
}

export function isWithinPolicy(findingLevel, policy) {
  return findingLevel === "aiUse" && POLICIES_THAT_ALLOW_AI_USE_IN_VIEW.includes(policy);
}
