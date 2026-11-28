// SPDX-License-Identifier: AGPL-3.0-only
export const POLICIES = ["notAllowed", "allowedIfDisclosed", "allowed"];

const POLICY_WITH_EMPHASIS = {
  notAllowed: [plain("AI tools are "), emphasised("not"), plain(" allowed.")],
  allowedIfDisclosed: [plain("AI tools are allowed if they are disclosed.")],
  allowed: [plain("AI tools are allowed.")],
};

const POLICIES_THAT_ALLOW_AI_USE_IN_VIEW = ["allowedIfDisclosed", "allowed"];

export function policyInWords(policy) {
  return policyWithEmphasis(policy).map((part) => part.text).join("");
}

export function policyWithEmphasis(policy) {
  return POLICY_WITH_EMPHASIS[policy];
}

export function isWithinPolicy(findingLevel, policy) {
  return findingLevel === "aiUse" && POLICIES_THAT_ALLOW_AI_USE_IN_VIEW.includes(policy);
}

function plain(text) {
  return { text, isEmphasised: false };
}

function emphasised(text) {
  return { text, isEmphasised: true };
}
