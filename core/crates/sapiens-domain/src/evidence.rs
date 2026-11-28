// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::blind_spot::BlindSpot;
use crate::evidence_line::EvidenceLine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Assessment {
    ActiveUse,
    PassiveUse,
    Background,
    Idle,
}

impl Assessment {
    pub fn label(self) -> &'static str {
        match self {
            Assessment::ActiveUse => "In active use",
            Assessment::PassiveUse => "In passive use",
            Assessment::Background => "Background activity",
            Assessment::Idle => "Idle",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceLeaf {
    pub name: String,
    pub active: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    HiddenAssistant,
    Suspected,
    AiUse,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::HiddenAssistant => "Likely hidden AI assistant",
            Level::Suspected => "Worth a closer look",
            Level::AiUse => "Uses AI services",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiFinding {
    pub level: Level,
    pub label: String,
    pub evidence: Vec<EvidenceLine>,
}

impl AiFinding {
    pub(crate) fn new(level: Level, evidence: Vec<EvidenceLine>) -> Self {
        AiFinding { level, label: level.label().to_string(), evidence }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalSeconds {
    pub assessment: Assessment,
    pub label: String,
    pub seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEvidence {
    pub name: String,
    pub is_bundled_app: bool,
    pub assessment: Assessment,
    pub assessment_label: String,
    pub reason: String,
    pub flags: Vec<String>,
    pub ai: Option<AiFinding>,
    pub leaves: Vec<EvidenceLeaf>,
    pub totals: Vec<TotalSeconds>,
    pub is_user_facing: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    pub apps: Vec<AppEvidence>,
    pub not_covered: Vec<BlindSpot>,
    pub wants_origin: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_say_what_each_value_means() {
        assert_eq!(Assessment::ActiveUse.label(), "In active use");
        assert_eq!(Assessment::PassiveUse.label(), "In passive use");
        assert_eq!(Assessment::Background.label(), "Background activity");
        assert_eq!(Assessment::Idle.label(), "Idle");
        assert_eq!(Level::HiddenAssistant.label(), "Likely hidden AI assistant");
        assert_eq!(Level::Suspected.label(), "Worth a closer look");
        assert_eq!(Level::AiUse.label(), "Uses AI services");
    }

    #[test]
    fn levels_order_from_most_to_least_serious() {
        assert!(Level::HiddenAssistant < Level::Suspected);
        assert!(Level::Suspected < Level::AiUse);
    }

    #[test]
    fn the_wire_names_are_camel_case() {
        assert_eq!(serde_json::to_string(&Level::AiUse).unwrap(), "\"aiUse\"");
        assert_eq!(serde_json::to_string(&Assessment::ActiveUse).unwrap(), "\"activeUse\"");
    }
}
