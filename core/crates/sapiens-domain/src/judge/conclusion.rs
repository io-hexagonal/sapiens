// SPDX-License-Identifier: AGPL-3.0-only
use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::conclude_refusal::ConcludeRefusal;
use crate::evidence::{AiFinding, Assessment};
use crate::format_version::FormatVersion;
use crate::invitation::Invitation;
use crate::policy::Policy;
use crate::session_closing::SessionClosing;
use crate::session_opening::SessionOpening;
use crate::session_report::{AppReport, SessionFinding, SessionReport, SessionSummary, UsageSeconds};

use super::ai::Read;
use super::{add_seconds, EvidenceJudge};

impl EvidenceJudge {
    pub fn begin(&mut self, opening: SessionOpening) {
        *self = EvidenceJudge { opening: Some(opening), ..EvidenceJudge::default() };
    }

    /// # Errors
    /// Refuses when no session was begun, and while the origin of an app that bears on a finding is wanted.
    pub fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        let Some(opening) = &self.opening else { return Err(ConcludeRefusal::NotBegun) };
        let origins_wanted = self.apps_whose_origin_is_wanted();
        if !origins_wanted.is_empty() {
            return Err(ConcludeRefusal::OriginsWanted(origins_wanted));
        }
        let report = SessionReport {
            version: FormatVersion,
            invitation: opening.invitation().cloned(),
            session: SessionSummary {
                started_at: opening.started_at().clone(),
                ended_at: closing.ended_at,
                ended_by: closing.ended_by,
                is_rehearsal: opening.is_rehearsal(),
                seconds_covered: self.now,
            },
            not_covered: self.blind_spots.over_the_session(self.now),
            apps: self.app_reports(opening.invitation().map(Invitation::policy)),
            timeline: self.timeline.stretches().to_vec(),
        };
        *self = EvidenceJudge::default();
        Ok(report)
    }

    fn app_reports(&self, policy: Option<Policy>) -> Vec<AppReport> {
        let mut findings = self.ai_findings(Read::AfterTheSessionEnded);
        let still_known = self.history.iter().filter_map(|(name, history)| {
            let usage = history.standing.as_ref()?.assessment;
            let mut seconds = history.totals.clone();
            if let Some(from_before_it_was_forgotten) = self.seconds_by_assessment_of_forgotten_apps.get(name) {
                add_seconds(&mut seconds, from_before_it_was_forgotten);
            }
            let finding = findings.remove(name.as_str()).map(|finding| held_against(policy, finding));
            Some(app_report(name, usage, &seconds, history.listening_seconds, finding))
        });
        let forgotten = self
            .seconds_by_assessment_of_forgotten_apps
            .iter()
            .filter(|(name, _)| !self.history.contains_key(*name))
            .map(|(name, seconds)| app_report(name, Assessment::Idle, seconds, 0, None));
        let mut apps: Vec<AppReport> = still_known.chain(forgotten).collect();
        apps.sort_by_cached_key(most_actively_used_first);
        apps
    }
}

fn held_against(policy: Option<Policy>, finding: AiFinding) -> SessionFinding {
    SessionFinding {
        level: finding.level,
        label: finding.label,
        is_within_policy: policy.is_some_and(|policy| policy.allows(finding.level)),
        evidence: finding.evidence,
    }
}

fn app_report(
    name: &str,
    usage: Assessment,
    seconds_by_assessment: &BTreeMap<Assessment, u32>,
    microphone_seconds: u32,
    finding: Option<SessionFinding>,
) -> AppReport {
    let seconds_by_usage = seconds_by_assessment
        .iter()
        .map(|(usage, seconds)| UsageSeconds { usage: *usage, label: usage.label().to_string(), seconds: *seconds })
        .collect();
    AppReport {
        name: name.to_string(),
        usage,
        usage_label: usage.label().to_string(),
        seconds_by_usage,
        microphone_seconds,
        finding,
    }
}

fn most_actively_used_first(app: &AppReport) -> (Reverse<u32>, Reverse<u32>, Reverse<u32>, String) {
    (
        Reverse(app.seconds_in(Assessment::ActiveUse)),
        Reverse(app.seconds_in(Assessment::PassiveUse)),
        Reverse(app.seconds_in(Assessment::Background)),
        app.name.to_lowercase(),
    )
}
