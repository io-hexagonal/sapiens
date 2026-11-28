// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{AiFinding, Assessment, Level, Provenance, Report, SecondSnapshot, SessionContext, Signature};
use serde::{Deserialize, Serialize};

/// A session described second by second, with the verdict it should end on.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    /// What the scenario is about, for people.
    pub description: String,
    /// Where apps come from. An app not listed here is an ordinary one: signed by a
    /// developer, installed in the usual place, and started by nothing in particular.
    #[serde(default)]
    pub origins: BTreeMap<String, Provenance>,
    pub steps: Vec<Step>,
    /// How many times the whole list of steps is played, for sessions with a rhythm.
    #[serde(default = "once")]
    pub loops: u32,
    pub expect: Expectations,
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expectations {
    #[serde(default)]
    pub apps: Vec<Expectation>,
    /// How many notes about blind spots the last report should carry.
    #[serde(default)]
    pub notes: Option<usize>,
}

/// What the last report should say about one app. Anything left out is not checked.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expectation {
    pub app: String,
    /// The app should not be in the report at all.
    #[serde(default)]
    pub absent: bool,
    #[serde(default)]
    pub ai: Option<ExpectedAi>,
    #[serde(default)]
    pub assessment: Option<Assessment>,
    /// Each of these must appear somewhere in the AI evidence.
    #[serde(default)]
    pub evidence_contains: Vec<String>,
    /// Each of these must appear somewhere in the privacy flags.
    #[serde(default)]
    pub flags_contain: Vec<String>,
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
        let ordinary = || Provenance { signature: Signature::Developer, ..Provenance::default() };
        self.origins.get(app).cloned().unwrap_or_else(ordinary)
    }

    /// Compares the last report with the expectations. Returns one line per mismatch.
    pub fn check(&self, report: &Report) -> Vec<String> {
        let mut failures: Vec<String> = Vec::new();
        if !report.wants_origin.is_empty() {
            failures.push(format!("questions about origins were left unanswered: {:?}", report.wants_origin));
        }
        if let Some(notes) = self.expect.notes {
            if report.notes.len() != notes {
                failures.push(format!("expected {notes} notes, found {}: {:?}", report.notes.len(), report.notes));
            }
        }
        for expected in &self.expect.apps {
            let app = &expected.app;
            let found = report.apps.iter().find(|evidence| &evidence.name == app);
            let Some(found) = found else {
                if !expected.absent {
                    failures.push(format!("{app}: expected in the report, but it is missing"));
                }
                continue;
            };
            if expected.absent {
                failures.push(format!("{app}: expected to be absent, but it is in the report"));
                continue;
            }
            if let Some(expected_ai) = expected.ai {
                let actual = ExpectedAi::describing(found.ai.as_ref());
                if actual != expected_ai {
                    failures.push(format!("{app}: expected AI verdict {expected_ai:?}, found {actual:?}"));
                }
            }
            if let Some(assessment) = expected.assessment {
                if found.assessment != assessment {
                    failures.push(format!("{app}: expected {assessment:?}, found {:?}", found.assessment));
                }
            }
            let evidence = found.ai.as_ref().map(|finding| finding.evidence.as_slice()).unwrap_or_default();
            for needle in &expected.evidence_contains {
                if !evidence.iter().any(|line| line.contains(needle)) {
                    failures.push(format!("{app}: no AI evidence contains {needle:?}; evidence was {evidence:?}"));
                }
            }
            for needle in &expected.flags_contain {
                if !found.flags.iter().any(|flag| flag.contains(needle)) {
                    failures.push(format!("{app}: no flag contains {needle:?}; flags were {:?}", found.flags));
                }
            }
        }
        failures
    }
}

/// The AI verdict an app should end on: one of the levels, or none at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExpectedAi {
    None,
    AiUse,
    Suspected,
    HiddenAssistant,
}

impl ExpectedAi {
    fn describing(finding: Option<&AiFinding>) -> ExpectedAi {
        match finding.map(|finding| finding.level) {
            None => ExpectedAi::None,
            Some(Level::AiUse) => ExpectedAi::AiUse,
            Some(Level::Suspected) => ExpectedAi::Suspected,
            Some(Level::HiddenAssistant) => ExpectedAi::HiddenAssistant,
        }
    }
}
