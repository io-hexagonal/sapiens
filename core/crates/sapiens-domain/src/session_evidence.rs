// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;
use std::fmt;

use crate::blind_spot::BlindSpot;
use crate::evidence::{AiFinding, Assessment};
use crate::focus_stretch::FocusStretch;

#[derive(Debug, Clone, PartialEq)]
pub struct SessionEvidence {
    pub seconds_covered: u64,
    pub not_covered: Vec<BlindSpot>,
    pub apps: Vec<AppOverTheSession>,
    pub timeline: Vec<FocusStretch>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppOverTheSession {
    pub name: String,
    pub usage: Assessment,
    pub seconds_by_usage: BTreeMap<Assessment, u32>,
    pub microphone_seconds: u32,
    pub finding: Option<AiFinding>,
}

impl AppOverTheSession {
    pub fn seconds_in(&self, usage: Assessment) -> u32 {
        self.seconds_by_usage.get(&usage).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginsWanted(pub Vec<String>);

impl fmt::Display for OriginsWanted {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "findings are withheld until the origin of these apps is known: {}", self.0.join(", "))
    }
}
