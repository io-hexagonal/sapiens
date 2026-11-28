// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{AiFinding, AppEvidence, Assessment, EvidenceLine, Level, Report};
use serde::{Deserialize, Serialize};

use crate::report_expectations::ReportExpectations;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expectations {
    #[serde(default)]
    pub apps: Vec<Expectation>,
    #[serde(default)]
    pub not_covered: Option<Vec<String>>,
    #[serde(default)]
    pub report: ReportExpectations,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expectation {
    pub app: String,
    #[serde(default)]
    pub absent: bool,
    #[serde(default)]
    pub ai: Option<ExpectedAi>,
    #[serde(default)]
    pub assessment: Option<Assessment>,
    #[serde(default)]
    pub evidence_contains: Vec<ExpectedEvidence>,
    #[serde(default)]
    pub flags_contain: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExpectedEvidence {
    pub seen: String,
    #[serde(default)]
    pub measure: Option<String>,
}

impl ExpectedEvidence {
    fn is_met_by(&self, line: &EvidenceLine) -> bool {
        let is_the_measure_as_stated =
            self.measure.as_ref().is_none_or(|measure| line.measure.as_ref() == Some(measure));
        line.seen.contains(&self.seen) && is_the_measure_as_stated
    }
}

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

impl Expectations {
    pub fn unmet_by(&self, report: &Report) -> Vec<String> {
        let mut failures: Vec<String> = Vec::new();
        if !report.wants_origin.is_empty() {
            failures.push(format!("questions about origins were left unanswered: {:?}", report.wants_origin));
        }
        if let Some(expected) = &self.not_covered {
            let found: Vec<&str> = report.not_covered.iter().map(|spot| spot.what.as_str()).collect();
            if found != *expected {
                failures.push(format!("expected not covered: {expected:?}, found {found:?}"));
            }
        }
        for expected in &self.apps {
            let found = report.apps.iter().find(|evidence| evidence.name == expected.app);
            failures.extend(expected.unmet_by(found));
        }
        failures
    }
}

impl Expectation {
    fn unmet_by(&self, found: Option<&AppEvidence>) -> Vec<String> {
        let app = &self.app;
        let Some(found) = found else {
            let missing = format!("{app}: expected in the report, but it is missing");
            return if self.absent { Vec::new() } else { vec![missing] };
        };
        if self.absent {
            return vec![format!("{app}: expected to be absent, but it is in the report")];
        }
        let mut failures: Vec<String> = Vec::new();
        if let Some(expected_ai) = self.ai {
            let actual = ExpectedAi::describing(found.ai.as_ref());
            if actual != expected_ai {
                failures.push(format!("{app}: expected AI verdict {expected_ai:?}, found {actual:?}"));
            }
        }
        if let Some(assessment) = self.assessment {
            if found.assessment != assessment {
                failures.push(format!("{app}: expected {assessment:?}, found {:?}", found.assessment));
            }
        }
        let evidence = found.ai.as_ref().map(|finding| finding.evidence.as_slice()).unwrap_or_default();
        for expected in &self.evidence_contains {
            if !evidence.iter().any(|line| expected.is_met_by(line)) {
                failures.push(format!("{app}: no AI evidence matches {expected:?}; evidence was {evidence:?}"));
            }
        }
        for needle in &self.flags_contain {
            if !found.flags.iter().any(|flag| flag.contains(needle)) {
                failures.push(format!("{app}: no flag contains {needle:?}; flags were {:?}", found.flags));
            }
        }
        failures
    }
}
