// SPDX-License-Identifier: AGPL-3.0-only
const EVIDENCE_IS_NOT_PROOF = "It is evidence, not proof: it shows what this program did, not what the candidate did with it.";

const WITHIN_POLICY_IN_WORDS = {
  allowedIfDisclosed: "Your policy allows AI tools that were disclosed, so this is within it. Compare it with what the candidate told you.",
  allowed: "Your policy allows AI tools, so this is within it.",
};

const AI_USE_OUTSIDE_POLICY = "Your policy does not allow AI tools, so this is outside it if it is what it looks like.";
const A_TOOL_KEPT_OUT_OF_SIGHT = "A tool kept out of sight is never within policy, so this is outside yours if it is what it looks like.";

export function readingHelp({ appName, finding, policy, isRehearsal }) {
  return {
    comparison: comparisonWithPolicy(finding, policy, isRehearsal),
    limits: EVIDENCE_IS_NOT_PROOF,
    question: questionToAsk(appName, finding, policy),
  };
}

function comparisonWithPolicy(finding, policy, isRehearsal) {
  if (isRehearsal) {
    return "This was a rehearsal, sent to nobody. It shows what a session would have reported.";
  }
  if (finding.isWithinPolicy) {
    return WITHIN_POLICY_IN_WORDS[policy];
  }
  return finding.level === "aiUse" ? AI_USE_OUTSIDE_POLICY : A_TOOL_KEPT_OUT_OF_SIGHT;
}

function questionToAsk(appName, finding, policy) {
  if (finding.isWithinPolicy && policy === "allowedIfDisclosed") {
    return `Ask which AI tools were used, and whether ${appName} was one of them.`;
  }
  return `Ask what ${appName} is and what it was for.`;
}
