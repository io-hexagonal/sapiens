// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;
use std::fmt;

use crate::blind_spot::BlindSpot;
use crate::camera_and_microphone::CameraAndMicrophone;
use crate::evidence::{AiFinding, Usage};
use crate::focus_stretch::FocusStretch;
use crate::icon::Icon;

#[derive(Debug, Clone, PartialEq)]
pub struct SessionEvidence {
    pub seconds_covered: u64,
    pub not_covered: Vec<BlindSpot>,
    pub apps: Vec<AppOverTheSession>,
    pub parts_of_the_operating_system_left_out: u32,
    pub timeline: Vec<FocusStretch>,
    pub devices: DevicesOverTheSession,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DevicesOverTheSession {
    pub camera_and_microphone: CameraAndMicrophone,
    pub not_covered: Vec<BlindSpot>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppOverTheSession {
    pub name: String,
    pub icon: Option<Icon>,
    pub usage_at_the_end: Usage,
    pub seconds_by_usage: BTreeMap<Usage, u32>,
    pub microphone_seconds: u32,
    pub finding: Option<AiFinding>,
}

impl AppOverTheSession {
    pub fn seconds_in(&self, usage: Usage) -> u32 {
        self.seconds_by_usage.get(&usage).copied().unwrap_or(0)
    }

    pub fn was_never_in_active_or_passive_use(&self) -> bool {
        self.seconds_in(Usage::ActiveUse) == 0 && self.seconds_in(Usage::PassiveUse) == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginsWanted(pub Vec<String>);

impl fmt::Display for OriginsWanted {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "findings are withheld until the origin of these apps is known: {}", self.0.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_seconds(seconds_by_usage: &[(Usage, u32)]) -> AppOverTheSession {
        AppOverTheSession {
            name: "agent".to_string(),
            icon: None,
            usage_at_the_end: Usage::Idle,
            seconds_by_usage: seconds_by_usage.iter().copied().collect(),
            microphone_seconds: 0,
            finding: None,
        }
    }

    #[test]
    fn one_second_of_active_or_passive_use_is_use_and_background_and_idle_seconds_are_not() {
        assert!(with_seconds(&[]).was_never_in_active_or_passive_use());
        assert!(with_seconds(&[(Usage::Background, 900), (Usage::Idle, 900)]).was_never_in_active_or_passive_use());
        assert!(!with_seconds(&[(Usage::Background, 900), (Usage::PassiveUse, 1)]).was_never_in_active_or_passive_use());
        assert!(!with_seconds(&[(Usage::Idle, 900), (Usage::ActiveUse, 1)]).was_never_in_active_or_passive_use());
    }
}
