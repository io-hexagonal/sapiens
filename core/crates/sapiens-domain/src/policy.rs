// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::evidence::Level;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Policy {
    NotAllowed,
    AllowedIfDisclosed,
    Allowed,
}

impl Policy {
    pub fn allows(self, level: Level) -> bool {
        match (self, level) {
            (Policy::AllowedIfDisclosed | Policy::Allowed, Level::AiUse) => true,
            (Policy::NotAllowed, Level::AiUse) | (_, Level::Suspected | Level::HiddenAssistant) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_POLICY: [Policy; 3] = [Policy::NotAllowed, Policy::AllowedIfDisclosed, Policy::Allowed];

    #[test]
    fn ai_in_the_open_is_within_every_policy_that_allows_ai() {
        assert!(!Policy::NotAllowed.allows(Level::AiUse));
        assert!(Policy::AllowedIfDisclosed.allows(Level::AiUse));
        assert!(Policy::Allowed.allows(Level::AiUse));
    }

    #[test]
    fn a_tool_kept_out_of_sight_is_never_within_policy() {
        for policy in EVERY_POLICY {
            assert!(!policy.allows(Level::Suspected), "{policy:?}");
            assert!(!policy.allows(Level::HiddenAssistant), "{policy:?}");
        }
    }

    #[test]
    fn the_wire_names_are_those_of_the_format() {
        let names: Vec<String> = EVERY_POLICY.iter().map(|policy| serde_json::to_string(policy).unwrap()).collect();
        assert_eq!(names, ["\"notAllowed\"", "\"allowedIfDisclosed\"", "\"allowed\""]);
        assert!(serde_json::from_str::<Policy>("\"sometimes\"").is_err());
    }
}
