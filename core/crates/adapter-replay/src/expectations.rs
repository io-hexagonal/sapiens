// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{AiFinding, AiFindingLevel, AppEvidence, EvidenceLine, EvidenceThisSecond, Usage};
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
    pub session_report: ReportExpectations,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expectation {
    pub app: String,
    #[serde(default)]
    pub is_absent: bool,
    #[serde(default)]
    pub finding: Option<ExpectedFinding>,
    #[serde(default)]
    pub usage: Option<Usage>,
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
    #[serde(default)]
    pub services: Option<Vec<String>>,
}

impl ExpectedEvidence {
    fn is_met_by(&self, line: &EvidenceLine) -> bool {
        let is_the_measure_as_stated =
            self.measure.as_ref().is_none_or(|measure| line.measure.as_ref() == Some(measure));
        let are_the_services_as_stated = self.services.as_ref().is_none_or(|services| line.services == *services);
        line.seen.contains(&self.seen) && is_the_measure_as_stated && are_the_services_as_stated
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExpectedFinding {
    None,
    AiUse,
    Suspected,
    HiddenAssistant,
}

impl ExpectedFinding {
    fn describing(finding: Option<&AiFinding>) -> ExpectedFinding {
        match finding.map(|finding| finding.level) {
            None => ExpectedFinding::None,
            Some(AiFindingLevel::AiUse) => ExpectedFinding::AiUse,
            Some(AiFindingLevel::Suspected) => ExpectedFinding::Suspected,
            Some(AiFindingLevel::HiddenAssistant) => ExpectedFinding::HiddenAssistant,
        }
    }
}

impl Expectations {
    pub fn unmet_by(&self, evidence: &EvidenceThisSecond) -> Vec<String> {
        let mut failures: Vec<String> = Vec::new();
        if !evidence.origins_wanted.is_empty() {
            failures.push(format!("questions about origins were left unanswered: {:?}", evidence.origins_wanted));
        }
        if let Some(expected) = &self.not_covered {
            let found: Vec<&str> = evidence.not_covered.iter().map(|spot| spot.what.as_str()).collect();
            if found != *expected {
                failures.push(format!("expected not covered: {expected:?}, found {found:?}"));
            }
        }
        for expected in &self.apps {
            let found = evidence.apps.iter().find(|app| app.name == expected.app);
            failures.extend(expected.unmet_by(found));
        }
        failures
    }
}

impl Expectation {
    fn unmet_by(&self, found: Option<&AppEvidence>) -> Vec<String> {
        let app = &self.app;
        let Some(found) = found else {
            let missing = format!("{app}: expected in the evidence, but it is missing");
            return if self.is_absent { Vec::new() } else { vec![missing] };
        };
        if self.is_absent {
            return vec![format!("{app}: expected to be absent, but it is in the evidence")];
        }
        let mut failures: Vec<String> = Vec::new();
        if let Some(expected_finding) = self.finding {
            let actual = ExpectedFinding::describing(found.finding.as_ref());
            if actual != expected_finding {
                failures.push(format!("{app}: expected AI finding {expected_finding:?}, found {actual:?}"));
            }
        }
        if let Some(usage) = self.usage {
            if found.usage != usage {
                failures.push(format!("{app}: expected {usage:?}, found {:?}", found.usage));
            }
        }
        let evidence = found.finding.as_ref().map(|finding| finding.evidence.as_slice()).unwrap_or_default();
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
