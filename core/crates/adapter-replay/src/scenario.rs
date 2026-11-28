// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{
    EndedBy, NotAUtcTimestamp, Provenance, Report, SecondSnapshot, SessionClosing, SessionContext, SessionOpening,
    SessionReport, Signature, UtcTimestamp,
};
use serde::{Deserialize, Serialize};

use crate::expectations::Expectations;

const START_WHEN_NONE_IS_STATED: &str = "2026-12-04T10:00:00Z";
const END_WHEN_NONE_IS_STATED: &str = "2026-12-04T10:45:00Z";

/// A session described second by second, with the verdict it should end on.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "StatedScenario")]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub origins: BTreeMap<String, Provenance>,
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
    origins: BTreeMap<String, Provenance>,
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
    type Error = NotAUtcTimestamp;

    fn try_from(stated: StatedScenario) -> Result<Self, Self::Error> {
        let opening = match stated.session.begin {
            Some(opening) => opening,
            None => SessionOpening::rehearsal(None, UtcTimestamp::try_from(START_WHEN_NONE_IS_STATED)?),
        };
        let closing = match stated.session.conclude {
            Some(closing) => closing,
            None => SessionClosing {
                ended_at: UtcTimestamp::try_from(END_WHEN_NONE_IS_STATED)?,
                ended_by: EndedBy::Schedule,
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

/// The same second, repeated.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Step {
    #[serde(default = "once")]
    pub repeat: u32,
    #[serde(default)]
    pub snapshot: SecondSnapshot,
    #[serde(default)]
    pub context: SessionContext,
}

/// One second, ready to hand to a session.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub snapshot: SecondSnapshot,
    pub context: SessionContext,
}

fn once() -> u32 {
    1
}

impl Scenario {
    /// Reads a scenario.
    ///
    /// # Errors
    /// Says what is wrong when the text is not a scenario: invalid JSON, a missing field, or
    /// a field this format does not have (so a misspelt expectation cannot pass unnoticed).
    pub fn from_json(text: &str) -> Result<Scenario, String> {
        serde_json::from_str(text).map_err(|error| format!("the scenario is not valid: {error}"))
    }

    /// Every second of the session, in order.
    pub fn frames(&self) -> Vec<Frame> {
        let steps = self.steps.iter().cycle().take(self.steps.len() * self.loops as usize);
        steps
            .flat_map(|step| {
                let frame = Frame { snapshot: step.snapshot.clone(), context: step.context.clone() };
                std::iter::repeat_n(frame, step.repeat as usize)
            })
            .collect()
    }

    /// Where an app comes from, as this scenario tells it.
    pub fn origin_of(&self, app: &str) -> Provenance {
        origin_as_told(&self.origins, app)
    }

    pub fn check(&self, report: &Report) -> Vec<String> {
        self.expect.unmet_by(report)
    }

    pub fn check_concluded(&self, report: &SessionReport) -> Vec<String> {
        self.expect.report.unmet_by(report)
    }
}
pub(crate) fn origin_as_told(origins: &BTreeMap<String, Provenance>, app: &str) -> Provenance {
    let ordinary = || Provenance { signature: Signature::Developer, ..Provenance::default() };
    origins.get(app).cloned().unwrap_or_else(ordinary)
}
