// SPDX-License-Identifier: AGPL-3.0-only
use std::cmp::Reverse;

use crate::evidence::Usage;
use crate::session_evidence::{AppOverTheSession, OriginsWanted, SessionEvidence};

use super::ai::Moment;
use super::blind_spots::the_rules_restarted_over_the_session;
use super::{add_seconds, EvidenceJudge};

impl EvidenceJudge {
    /// # Errors
    /// Refuses while the origin of an app that bears on a finding is wanted.
    pub fn evidence_over_the_session(&self) -> Result<SessionEvidence, OriginsWanted> {
        let origins_wanted = self.origins_wanted();
        if !origins_wanted.is_empty() {
            return Err(OriginsWanted(origins_wanted));
        }
        let rules_restarted = self.seconds_before_the_rules_restarted.map(the_rules_restarted_over_the_session);
        Ok(SessionEvidence {
            seconds_covered: self.seconds_observed,
            not_covered: rules_restarted
                .into_iter()
                .chain(self.blind_spots.over_the_session(self.seconds_observed))
                .collect(),
            apps: self.apps_over_the_session(),
            timeline: self.timeline.stretches().to_vec(),
        })
    }

    fn apps_over_the_session(&self) -> Vec<AppOverTheSession> {
        let mut findings = self.ai_findings(Moment::AfterTheSessionEnded);
        let still_known = self.history.iter().filter_map(|(name, history)| {
            let mut seconds_by_usage = history.seconds_by_usage.clone();
            if let Some(from_before_it_was_forgotten) = self.seconds_by_usage_of_forgotten_apps.get(name) {
                add_seconds(&mut seconds_by_usage, from_before_it_was_forgotten);
            }
            Some(AppOverTheSession {
                name: name.clone(),
                usage_at_the_end: history.standing.as_ref()?.usage,
                seconds_by_usage,
                microphone_seconds: history.microphone_seconds,
                finding: findings.remove(name.as_str()),
            })
        });
        let forgotten =
            self.seconds_by_usage_of_forgotten_apps.iter().filter(|(name, _)| !self.history.contains_key(*name)).map(
                |(name, seconds_by_usage)| AppOverTheSession {
                    name: name.clone(),
                    usage_at_the_end: Usage::Idle,
                    seconds_by_usage: seconds_by_usage.clone(),
                    microphone_seconds: 0,
                    finding: None,
                },
            );
        let mut apps: Vec<AppOverTheSession> = still_known.chain(forgotten).collect();
        apps.sort_by_cached_key(most_actively_used_first);
        apps
    }
}

fn most_actively_used_first(app: &AppOverTheSession) -> (Reverse<u32>, Reverse<u32>, Reverse<u32>, String) {
    (
        Reverse(app.seconds_in(Usage::ActiveUse)),
        Reverse(app.seconds_in(Usage::PassiveUse)),
        Reverse(app.seconds_in(Usage::Background)),
        app.name.to_lowercase(),
    )
}
