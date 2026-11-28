// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::blind_spot::BlindSpot;
use crate::evidence_line::EvidenceLine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Usage {
    ActiveUse,
    PassiveUse,
    Background,
    Idle,
}

impl Usage {
    pub fn label(self) -> &'static str {
        match self {
            Usage::ActiveUse => "In active use",
            Usage::PassiveUse => "In passive use",
            Usage::Background => "Background activity",
            Usage::Idle => "Idle",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Surface {
    pub name: String,
    pub is_active: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FindingLevel {
    HiddenAssistant,
    Suspected,
    AiUse,
}

impl FindingLevel {
    pub fn label(self) -> &'static str {
        match self {
            FindingLevel::HiddenAssistant => "Likely hidden AI assistant",
            FindingLevel::Suspected => "Worth a closer look",
            FindingLevel::AiUse => "Uses AI services",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiFinding {
    pub level: FindingLevel,
    pub label: String,
    pub evidence: Vec<EvidenceLine>,
}

impl AiFinding {
    pub(crate) fn new(level: FindingLevel, evidence: Vec<EvidenceLine>) -> Self {
        AiFinding { level, label: level.label().to_string(), evidence }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UsageSeconds {
    pub usage: Usage,
    pub label: String,
    pub seconds: u32,
}

impl UsageSeconds {
    pub(crate) fn of_each_usage(seconds_by_usage: &BTreeMap<Usage, u32>) -> Vec<UsageSeconds> {
        seconds_by_usage
            .iter()
            .map(|(usage, seconds)| UsageSeconds { usage: *usage, label: usage.label().to_string(), seconds: *seconds })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEvidence {
    pub name: String,
    pub usage: Usage,
    pub usage_label: String,
    pub reason: String,
    pub flags: Vec<String>,
    pub finding: Option<AiFinding>,
    pub surfaces: Vec<Surface>,
    pub seconds_by_usage: Vec<UsageSeconds>,
    pub is_user_facing: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvidenceThisSecond {
    pub apps: Vec<AppEvidence>,
    pub not_covered: Vec<BlindSpot>,
    pub origins_wanted: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_say_what_each_value_means() {
        assert_eq!(Usage::ActiveUse.label(), "In active use");
        assert_eq!(Usage::PassiveUse.label(), "In passive use");
        assert_eq!(Usage::Background.label(), "Background activity");
        assert_eq!(Usage::Idle.label(), "Idle");
        assert_eq!(FindingLevel::HiddenAssistant.label(), "Likely hidden AI assistant");
        assert_eq!(FindingLevel::Suspected.label(), "Worth a closer look");
        assert_eq!(FindingLevel::AiUse.label(), "Uses AI services");
    }

    #[test]
    fn levels_order_from_most_to_least_serious() {
        assert!(FindingLevel::HiddenAssistant < FindingLevel::Suspected);
        assert!(FindingLevel::Suspected < FindingLevel::AiUse);
    }

    #[test]
    fn the_wire_names_are_camel_case() {
        assert_eq!(serde_json::to_string(&FindingLevel::AiUse).unwrap(), "\"aiUse\"");
        assert_eq!(serde_json::to_string(&Usage::ActiveUse).unwrap(), "\"activeUse\"");
    }
}
