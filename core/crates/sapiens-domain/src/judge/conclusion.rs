// SPDX-License-Identifier: AGPL-3.0-only
use std::cmp::Reverse;

use crate::evidence::Usage;
use crate::session_evidence::{AppOverTheSession, OriginsWanted, SessionEvidence};

use super::ai::Moment;
use super::coverage::the_rules_restarted_over_the_session;
use super::{add_seconds, EvidenceJudge};

struct AppSeen {
    app: AppOverTheSession,
    is_a_part_of_the_operating_system_that_bears_on_no_ai_finding: bool,
}

impl AppSeen {
    fn is_left_out(&self) -> bool {
        self.is_a_part_of_the_operating_system_that_bears_on_no_ai_finding
            && self.app.was_never_in_active_or_passive_use()
    }
}

impl EvidenceJudge {
    /// # Errors
    /// Refuses while the origin of an app the rules follow is wanted.
    pub fn evidence_over_the_session(&self) -> Result<SessionEvidence, OriginsWanted> {
        let origins_wanted = self.origins_wanted();
        if !origins_wanted.is_empty() {
            return Err(OriginsWanted(origins_wanted));
        }
        let rules_restarted = self.seconds_before_the_rules_restarted.map(the_rules_restarted_over_the_session);
        let (left_out, listed): (Vec<AppSeen>, Vec<AppSeen>) =
            self.apps_over_the_session().into_iter().partition(AppSeen::is_left_out);
        let mut apps: Vec<AppOverTheSession> = listed.into_iter().map(|seen| seen.app).collect();
        apps.sort_by_cached_key(most_actively_used_first);
        Ok(SessionEvidence {
            seconds_covered: self.seconds_observed,
            not_covered: rules_restarted
                .into_iter()
                .chain(self.coverage.over_the_session(self.seconds_observed))
                .collect(),
            apps,
            parts_of_the_operating_system_left_out: u32::try_from(left_out.len()).unwrap_or(u32::MAX),
            timeline: self.timeline.stretches().to_vec(),
            devices: self.devices.over_the_session(self.seconds_observed, self.seconds_before_the_rules_restarted),
        })
    }

    fn apps_over_the_session(&self) -> Vec<AppSeen> {
        let mut findings = self.ai_findings(Moment::AfterTheSessionEnded);
        let still_known = self.followed_apps.iter().filter_map(|(name, followed)| {
            let history = &followed.history;
            let mut seconds_by_usage = history.seconds_by_usage.clone();
            let forgotten_before = self.forgotten_apps.get(name);
            if let Some(forgotten_before) = forgotten_before {
                add_seconds(&mut seconds_by_usage, &forgotten_before.seconds_by_usage);
            }
            let is_part_of_the_operating_system = followed.is_part_of_the_operating_system()
                && forgotten_before.is_none_or(|forgotten| forgotten.is_part_of_the_operating_system);
            let finding = findings.remove(name.as_str());
            Some(AppSeen {
                app: AppOverTheSession {
                    name: name.clone(),
                    icon: finding.as_ref().and_then(|_| followed.origin()?.icon.clone()),
                    usage_at_the_end: history.standing.as_ref()?.usage,
                    seconds_by_usage,
                    microphone_seconds: history.microphone_seconds,
                    finding,
                },
                is_a_part_of_the_operating_system_that_bears_on_no_ai_finding: is_part_of_the_operating_system
                    && !history.bears_on_ai(),
            })
        });
        let forgotten = self.forgotten_apps.iter().filter(|(name, _)| !self.followed_apps.contains_key(*name)).map(
            |(name, forgotten)| AppSeen {
                app: AppOverTheSession {
                    name: name.clone(),
                    icon: None,
                    usage_at_the_end: Usage::Idle,
                    seconds_by_usage: forgotten.seconds_by_usage.clone(),
                    microphone_seconds: 0,
                    finding: None,
                },
                is_a_part_of_the_operating_system_that_bears_on_no_ai_finding: forgotten
                    .is_part_of_the_operating_system,
            },
        );
        still_known.chain(forgotten).collect()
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
