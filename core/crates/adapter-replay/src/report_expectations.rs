// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt::Debug;

use sapiens_domain::{EndedBy, FocusStretch, SessionReport};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportExpectations {
    #[serde(default)]
    pub has_invitation: Option<bool>,
    #[serde(default)]
    pub is_rehearsal: Option<bool>,
    #[serde(default)]
    pub ended_by: Option<EndedBy>,
    #[serde(default)]
    pub seconds_covered: Option<u64>,
    #[serde(default)]
    pub not_covered: Option<Vec<String>>,
    #[serde(default)]
    pub apps: Vec<ReportedAppExpectation>,
    #[serde(default)]
    pub parts_of_the_operating_system_left_out: Option<u32>,
    #[serde(default)]
    pub timeline: Option<Vec<FocusStretch>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportedAppExpectation {
    pub app: String,
    #[serde(default)]
    pub is_absent: bool,
    #[serde(default)]
    pub has_finding: Option<bool>,
    #[serde(default)]
    pub is_within_policy: Option<bool>,
    #[serde(default)]
    pub microphone_seconds: Option<u32>,
    #[serde(default)]
    pub has_icon: Option<bool>,
}

impl ReportExpectations {
    pub fn unmet_by(&self, report: &SessionReport) -> Vec<String> {
        let not_covered: Vec<String> = report.not_covered.iter().map(|spot| spot.what.clone()).collect();
        let about_the_session = [
            difference("an invitation:", self.has_invitation.as_ref(), &report.invitation.is_some()),
            difference("a rehearsal:", self.is_rehearsal.as_ref(), &report.session.is_rehearsal),
            difference("ended by", self.ended_by.as_ref(), &report.session.ended_by),
            difference("seconds covered:", self.seconds_covered.as_ref(), &report.session.seconds_covered),
            difference("not covered:", self.not_covered.as_ref(), &not_covered),
            difference(
                "parts of the operating system left out:",
                self.parts_of_the_operating_system_left_out.as_ref(),
                &report.parts_of_the_operating_system_left_out,
            ),
            difference("the timeline", self.timeline.as_ref(), &report.timeline),
        ];
        let about_the_apps = self.apps.iter().flat_map(|expected| expected.unmet_by(report));
        about_the_session.into_iter().flatten().chain(about_the_apps).collect()
    }
}

fn difference<T: PartialEq + Debug>(what: &str, expected: Option<&T>, found: &T) -> Option<String> {
    let expected = expected.filter(|expected| *expected != found)?;
    Some(format!("report: expected {what} {expected:?}, found {found:?}"))
}

impl ReportedAppExpectation {
    fn unmet_by(&self, report: &SessionReport) -> Vec<String> {
        let app = &self.app;
        let found = report.apps.iter().find(|found| found.name == *app);
        if self.is_absent {
            return found.map(|_| format!("report: {app} should be absent")).into_iter().collect();
        }
        let Some(found) = found else {
            return vec![format!("report: {app} is missing")];
        };
        let mut failures: Vec<String> = Vec::new();
        if let Some(expected) = self.has_finding {
            if found.finding.is_some() != expected {
                failures.push(format!("report: {app}: expected a finding: {expected}, found {:?}", found.finding));
            }
        }
        let is_within_policy = found.finding.as_ref().map(|finding| finding.is_within_policy);
        match (self.is_within_policy, is_within_policy) {
            (Some(expected), Some(found)) if expected != found => {
                failures.push(format!("report: {app}: expected within policy {expected}, found {found}"));
            }
            (Some(_), None) => failures.push(format!("report: {app}: expected a finding, found none")),
            _ => {}
        }
        if let Some(expected) = self.microphone_seconds {
            if found.microphone_seconds != expected {
                failures.push(format!(
                    "report: {app}: expected {expected} microphone seconds, found {}",
                    found.microphone_seconds
                ));
            }
        }
        if let Some(expected) = self.has_icon {
            if found.icon.is_some() != expected {
                failures.push(format!("report: {app}: expected an icon {expected}, found {:?}", found.icon));
            }
        }
        failures
    }
}
