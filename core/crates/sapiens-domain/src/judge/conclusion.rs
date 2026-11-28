// SPDX-License-Identifier: AGPL-3.0-only
use std::cmp::Reverse;

use crate::evidence::Assessment;
use crate::session_evidence::{AppOverTheSession, OriginsWanted, SessionEvidence};

use super::ai::Read;
use super::{add_seconds, EvidenceJudge};

impl EvidenceJudge {
    /// # Errors
    /// Refuses while the origin of an app that bears on a finding is wanted.
    pub fn evidence_over_the_session(&self) -> Result<SessionEvidence, OriginsWanted> {
        let origins_wanted = self.apps_whose_origin_is_wanted();
        if !origins_wanted.is_empty() {
            return Err(OriginsWanted(origins_wanted));
        }
        Ok(SessionEvidence {
            seconds_covered: self.seconds_observed,
            not_covered: self.blind_spots.over_the_session(self.seconds_observed),
            apps: self.apps_over_the_session(),
            timeline: self.timeline.stretches().to_vec(),
        })
    }

    fn apps_over_the_session(&self) -> Vec<AppOverTheSession> {
        let mut findings = self.ai_findings(Read::AfterTheSessionEnded);
        let still_known = self.history.iter().filter_map(|(name, history)| {
            let mut seconds_by_usage = history.seconds_by_assessment.clone();
            if let Some(from_before_it_was_forgotten) = self.seconds_by_assessment_of_forgotten_apps.get(name) {
                add_seconds(&mut seconds_by_usage, from_before_it_was_forgotten);
            }
            Some(AppOverTheSession {
                name: name.clone(),
                usage: history.standing.as_ref()?.assessment,
                seconds_by_usage,
                microphone_seconds: history.listening_seconds,
                finding: findings.remove(name.as_str()),
            })
        });
        let forgotten = self
            .seconds_by_assessment_of_forgotten_apps
            .iter()
            .filter(|(name, _)| !self.history.contains_key(*name))
            .map(|(name, seconds_by_usage)| AppOverTheSession {
                name: name.clone(),
                usage: Assessment::Idle,
                seconds_by_usage: seconds_by_usage.clone(),
                microphone_seconds: 0,
                finding: None,
            });
        let mut apps: Vec<AppOverTheSession> = still_known.chain(forgotten).collect();
        apps.sort_by_cached_key(most_actively_used_first);
        apps
    }
}

fn most_actively_used_first(app: &AppOverTheSession) -> (Reverse<u32>, Reverse<u32>, Reverse<u32>, String) {
    (
        Reverse(app.seconds_in(Assessment::ActiveUse)),
        Reverse(app.seconds_in(Assessment::PassiveUse)),
        Reverse(app.seconds_in(Assessment::Background)),
        app.name.to_lowercase(),
    )
}
