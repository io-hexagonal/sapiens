// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{
    EndedBy, Environment, EvidenceThisSecond, Origin, ReportWriter, SecondSnapshot, SessionClosing, SessionOpening,
    SessionReport, Signature, UtcTimestamp,
};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

use crate::expectations::Expectations;

const START_WHEN_NONE_IS_STATED: &str = "2026-12-04T10:00:00Z";
const END_WHEN_NONE_IS_STATED: &str = "2026-12-04T10:45:00Z";
const VERSION_WHEN_NONE_IS_STATED: &str = "0.1";
const BUILD_WHEN_NONE_IS_STATED: &str = "1";

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "StatedScenario")]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub origins: BTreeMap<String, Origin>,
    pub opening: SessionOpening,
    pub closing: SessionClosing,
    pub steps: Vec<Step>,
    pub loops: u32,
    pub expect: Expectations,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StatedScenario {
    name: String,
    description: String,
    #[serde(default)]
    origins: BTreeMap<String, Origin>,
    #[serde(default)]
    session: StatedSession,
    steps: Vec<Step>,
    #[serde(default = "once")]
    loops: u32,
    expect: Expectations,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StatedSession {
    begin: Option<SessionOpening>,
    conclude: Option<SessionClosing>,
}

impl TryFrom<StatedScenario> for Scenario {
    type Error = String;

    fn try_from(stated: StatedScenario) -> Result<Self, Self::Error> {
        let opening = match stated.session.begin {
            Some(opening) => opening,
            None => SessionOpening::rehearsal(None, time(START_WHEN_NONE_IS_STATED)?),
        };
        let closing = match stated.session.conclude {
            Some(closing) => closing,
            None => SessionClosing {
                ended_at: time(END_WHEN_NONE_IS_STATED)?,
                ended_by: EndedBy::Schedule,
                written_by: ReportWriter::stating(VERSION_WHEN_NONE_IS_STATED, BUILD_WHEN_NONE_IS_STATED)
                    .map_err(|invalid| invalid.to_string())?,
            },
        };
        Ok(Scenario {
            name: stated.name,
            description: stated.description,
            origins: stated.origins,
            opening,
            closing,
            steps: stated.steps,
            loops: stated.loops,
            expect: stated.expect,
        })
    }
}

fn time(text: &str) -> Result<UtcTimestamp, String> {
    UtcTimestamp::try_from(text).map_err(|not_a_time| not_a_time.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Step {
    #[serde(default = "once")]
    pub repeat: u32,
    #[serde(
        default = "SecondSnapshot::quiet_with_the_network_in_view",
        deserialize_with = "snapshot_with_the_network_in_view_unless_stated"
    )]
    pub snapshot: SecondSnapshot,
    #[serde(
        default = "Environment::with_nothing_out_of_view",
        deserialize_with = "environment_with_nothing_out_of_view_unless_stated"
    )]
    pub environment: Environment,
}

fn snapshot_with_the_network_in_view_unless_stated<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<SecondSnapshot, D::Error> {
    stated_over(&SecondSnapshot::quiet_with_the_network_in_view(), &["isNetworkVisible"], deserializer)
}

fn environment_with_nothing_out_of_view_unless_stated<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Environment, D::Error> {
    let coverage_facts = [
        "canReadKeyboardFocus",
        "canCountInput",
        "canReadWhetherWindowsHideFromCapture",
        "canReadSoundInputs",
        "canReadCameras",
        "displayCount",
        "isMirrored",
        "isVirtualMachine",
    ];
    stated_over(&Environment::with_nothing_out_of_view(), &coverage_facts, deserializer)
}

fn stated_over<'de, Stated: Serialize + serde::de::DeserializeOwned, D: Deserializer<'de>>(
    when_not_stated: &Stated,
    coverage_facts: &[&str],
    deserializer: D,
) -> Result<Stated, D::Error> {
    let mut stated = serde_json::Map::deserialize(deserializer)?;
    let when_not_stated = serde_json::to_value(when_not_stated).map_err(D::Error::custom)?;
    for fact in coverage_facts {
        if !stated.contains_key(*fact) {
            stated.insert((*fact).to_string(), when_not_stated[*fact].clone());
        }
    }
    serde_json::from_value(serde_json::Value::Object(stated)).map_err(D::Error::custom)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub snapshot: SecondSnapshot,
    pub environment: Environment,
}

fn once() -> u32 {
    1
}

impl Scenario {
    /// # Errors
    /// Says what is wrong when the text is not a scenario.
    pub fn from_json(text: &str) -> Result<Scenario, String> {
        serde_json::from_str(text).map_err(|error| format!("the scenario is not valid: {error}"))
    }

    pub fn frames(&self) -> Vec<Frame> {
        let steps = self.steps.iter().cycle().take(self.steps.len() * self.loops as usize);
        steps
            .flat_map(|step| {
                let frame = Frame { snapshot: step.snapshot.clone(), environment: step.environment.clone() };
                std::iter::repeat_n(frame, step.repeat as usize)
            })
            .collect()
    }

    pub fn origin_of(&self, app: &str) -> Origin {
        origin_as_told(&self.origins, app)
    }

    pub fn check_evidence_this_second(&self, evidence: &EvidenceThisSecond) -> Vec<String> {
        self.expect.unmet_by(evidence)
    }

    pub fn check_session_report(&self, report: &SessionReport) -> Vec<String> {
        self.expect.session_report.unmet_by(report)
    }
}
pub(crate) fn origin_as_told(origins: &BTreeMap<String, Origin>, app: &str) -> Origin {
    let ordinary = || Origin { signature: Signature::Developer, ..Origin::default() };
    origins.get(app).cloned().unwrap_or_else(ordinary)
}
