// SPDX-License-Identifier: AGPL-3.0-only
const EVIDENCE_IS_NOT_PROOF = "It is evidence, not proof: it shows what this program did, not what the candidate did with it.";

const WITHIN_POLICY_IN_WORDS = {
  allowedIfDisclosed: "Your policy allows AI tools that were disclosed, so this is within it. Compare it with what the candidate told you.",
  allowed: "Your policy allows AI tools, so this is within it.",
};

const OUTSIDE_POLICY_IN_WORDS = {
  aiUse: "Your policy does not allow AI tools, so this is outside it if it is what it looks like.",
  suspected: "A tool kept out of sight is never within policy, so this is outside yours if it is what it looks like.",
  hiddenAssistant: "A tool kept out of sight is never within policy, so this is outside yours if it is what it looks like.",
};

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
  if (policy === null) {
    return "This session ran with no invitation, so there is no policy to compare it with.";
  }
  if (!finding.isWithinPolicy) {
    return OUTSIDE_POLICY_IN_WORDS[finding.level];
  }
  return WITHIN_POLICY_IN_WORDS[policy];
}

function questionToAsk(appName, finding, policy) {
  if (finding.isWithinPolicy && policy === "allowedIfDisclosed") {
    return `Ask which AI tools were used, and whether ${appName} was one of them.`;
  }
  return `Ask what ${appName} is and what it was for.`;
}
