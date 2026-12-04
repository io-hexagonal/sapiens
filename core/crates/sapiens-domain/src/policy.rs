// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::evidence::AiFindingLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Policy {
    NotAllowed,
    AllowedIfDisclosed,
    Allowed,
}

impl Policy {
    pub fn allows(self, level: AiFindingLevel) -> bool {
        match (self, level) {
            (Policy::AllowedIfDisclosed | Policy::Allowed, AiFindingLevel::AiUse) => true,
            (Policy::NotAllowed, AiFindingLevel::AiUse)
            | (_, AiFindingLevel::Suspected | AiFindingLevel::HiddenAssistant) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_POLICY: [Policy; 3] = [Policy::NotAllowed, Policy::AllowedIfDisclosed, Policy::Allowed];

    #[test]
    fn ai_in_the_open_is_within_every_policy_that_allows_ai() {
        assert!(!Policy::NotAllowed.allows(AiFindingLevel::AiUse));
        assert!(Policy::AllowedIfDisclosed.allows(AiFindingLevel::AiUse));
        assert!(Policy::Allowed.allows(AiFindingLevel::AiUse));
    }

    #[test]
    fn a_tool_kept_out_of_sight_is_never_within_policy() {
        for policy in EVERY_POLICY {
            assert!(!policy.allows(AiFindingLevel::Suspected), "{policy:?}");
            assert!(!policy.allows(AiFindingLevel::HiddenAssistant), "{policy:?}");
        }
    }

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Placement {
        policy: Policy,
        level: AiFindingLevel,
        is_within_policy: bool,
    }

    #[test]
    fn every_finding_is_placed_as_the_shared_policy_table_says() {
        let table: Vec<Placement> =
            serde_json::from_str(include_str!("../../../fixtures/formats/policy-table.json")).unwrap();
        assert_eq!(table.len(), 9, "three policies by three levels of finding");
        for placement in table {
            let Placement { policy, level, is_within_policy } = placement;
            assert_eq!(policy.allows(level), is_within_policy, "{level:?} under {policy:?}");
        }
    }

    #[test]
    fn the_wire_names_are_those_of_the_format() {
        let names: Vec<String> = EVERY_POLICY.iter().map(|policy| serde_json::to_string(policy).unwrap()).collect();
        assert_eq!(names, ["\"notAllowed\"", "\"allowedIfDisclosed\"", "\"allowed\""]);
        assert!(serde_json::from_str::<Policy>("\"sometimes\"").is_err());
    }
}
