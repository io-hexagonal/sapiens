// SPDX-License-Identifier: AGPL-3.0-only
mod ai;
mod conclusion;
mod coverage;
mod devices;
#[cfg(test)]
mod examples;
mod family;
mod focus;
mod followed_app;
mod forgotten;
mod history;
mod input;
mod reaction;
mod sample;
mod standing;
mod timeline;
mod usage;

use std::collections::BTreeMap;

use crate::environment::Environment;
use crate::evidence::{AiFinding, AppEvidence, EvidenceThisSecond, Usage, UsageSeconds};
use crate::observation_level::ObservationLevel;
use crate::origin::Origin;
use crate::snapshot::SecondSnapshot;

pub use coverage::not_covered_by_the_machine;
use coverage::Coverage;
use devices::DevicesSeen;

use followed_app::FollowedApp;
use forgotten::ForgottenApp;
use history::{keep_newest, MOST_SECONDS_OF_HISTORY};
use input::InputSecond;
use sample::Sample;
use standing::Standing;
use timeline::FocusTimeline;

#[derive(Debug, Default)]
pub struct EvidenceJudge {
    followed_apps: BTreeMap<String, FollowedApp>,
    recent_input: Vec<InputSecond>,
    seconds_observed: u64,
    seconds_not_observed: u64,
    coverage: Coverage,
    timeline: FocusTimeline,
    forgotten_apps: BTreeMap<String, ForgottenApp>,
    seconds_before_the_rules_restarted: Option<u64>,
    devices: DevicesSeen,
}

impl EvidenceJudge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn at(level: ObservationLevel) -> Self {
        EvidenceJudge { coverage: Coverage::at(level), ..Self::default() }
    }

    #[must_use]
    pub fn restarted(&self) -> Self {
        EvidenceJudge {
            seconds_before_the_rules_restarted: Some(self.seconds_since_the_session_began()),
            coverage: self.coverage.restarted(),
            ..Self::new()
        }
    }

    pub fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        self.seconds_not_observed =
            self.seconds_not_observed.saturating_add(u64::from(snapshot.seconds_not_observed_before_this_one));
        self.coverage.record(snapshot, environment);
        self.devices.record(snapshot, environment);
        self.timeline.record(focus::app_in_focus(snapshot), self.seconds_since_the_session_began());
        self.seconds_observed = self.seconds_observed.saturating_add(1);
        self.record(snapshot, environment);
        self.evidence_this_second()
    }

    pub fn learn(&mut self, origins: impl IntoIterator<Item = (String, Origin)>) -> EvidenceThisSecond {
        for (app, origin) in origins {
            if let Some(followed) = self.followed_apps.get_mut(&app) {
                followed.learn(origin);
            }
        }
        self.evidence_this_second()
    }

    fn seconds_since_the_session_began(&self) -> u64 {
        self.seconds_before_the_rules_restarted.unwrap_or(0).saturating_add(self.seconds_since_the_rules_began())
    }

    fn seconds_since_the_rules_began(&self) -> u64 {
        self.seconds_observed.saturating_add(self.seconds_not_observed)
    }

    fn record(&mut self, snapshot: &SecondSnapshot, environment: &Environment) {
        self.recent_input.push(InputSecond::of(snapshot));
        keep_newest(&mut self.recent_input, MOST_SECONDS_OF_HISTORY);

        let samples = sample::per_app(snapshot, environment);
        let this_second = self.seconds_since_the_rules_began();
        for (app, sample) in &samples {
            let is_already_followed = self.followed_apps.contains_key(app);
            if is_already_followed || sample.shows_any_activity() {
                self.followed_apps
                    .entry(app.clone())
                    .or_insert_with(|| FollowedApp::named(app))
                    .history
                    .push(sample.clone(), this_second);
            }
        }
        for (app, followed) in &mut self.followed_apps {
            if !samples.contains_key(app) {
                followed.history.push(Sample::default(), this_second);
            }
            if let Some(burst) = snapshot.connections.get(app) {
                followed.history.remember_destinations(&burst.destinations);
            }
        }
        self.forget_quiet_apps_keeping_their_seconds();

        for (app, FollowedApp { history, .. }) in &mut self.followed_apps {
            let reaction = reaction::describe(app, &history.samples, &self.recent_input);
            let reacts_to_input = reaction.is_some();
            let standing = Standing::of(history, reaction, snapshot.is_network_visible);
            history.settle(standing, reacts_to_input);
        }
    }

    fn forget_quiet_apps_keeping_their_seconds(&mut self) {
        let forgettable: Vec<String> = self
            .followed_apps
            .iter()
            .filter(|(_, followed)| followed.history.is_forgettable())
            .map(|(app, _)| app.clone())
            .collect();
        for app in forgettable {
            if let Some(followed) = self.followed_apps.remove(&app) {
                ForgottenApp::keep(
                    &mut self.forgotten_apps,
                    app,
                    &followed.history.seconds_by_usage,
                    followed.is_part_of_the_operating_system(),
                );
            }
        }
    }

    fn evidence_this_second(&self) -> EvidenceThisSecond {
        let origins_wanted = self.origins_wanted();
        let mut findings =
            if origins_wanted.is_empty() { self.ai_findings(ai::Moment::WhileTheSessionRuns) } else { BTreeMap::new() };
        let mut apps: Vec<AppEvidence> = self
            .followed_apps
            .iter()
            .filter_map(|(name, FollowedApp { history, .. })| {
                let standing = history.standing.as_ref()?;
                Some(AppEvidence {
                    name: name.clone(),
                    usage: standing.usage,
                    usage_label: standing.usage.label().to_string(),
                    reason: standing.reason.clone(),
                    flags: standing.flags.clone(),
                    finding: findings.remove(name.as_str()),
                    surfaces: standing.surfaces.clone(),
                    seconds_by_usage: UsageSeconds::of_each_usage(&history.seconds_by_usage),
                    is_user_facing: standing.is_user_facing,
                })
            })
            .collect();
        apps.sort_by_cached_key(|app| (app.usage, app.name.to_lowercase()));
        let rules_restarted = self.seconds_before_the_rules_restarted.map(coverage::the_rules_restarted_right_now);
        let not_covered = rules_restarted.into_iter().chain(self.coverage.right_now()).collect();
        EvidenceThisSecond { apps, not_covered, origins_wanted }
    }

    fn origins_wanted(&self) -> Vec<String> {
        self.followed_apps
            .iter()
            .filter(|(_, followed)| followed.is_its_origin_wanted())
            .map(|(app, _)| app.clone())
            .collect()
    }

    fn ai_findings(&self, moment: ai::Moment) -> BTreeMap<&str, AiFinding> {
        let local_model_runtimes: Vec<&str> = self
            .followed_apps
            .iter()
            .filter(|(_, followed)| followed.history.is_named_local_runtime)
            .map(|(app, _)| app.as_str())
            .collect();
        let surroundings = ai::Surroundings {
            seconds_since_the_rules_began: self.seconds_since_the_rules_began(),
            local_model_runtimes: &local_model_runtimes,
            moment,
        };
        self.followed_apps
            .iter()
            .filter_map(|(name, followed)| Some((name.as_str(), self.ai_finding(name, followed, &surroundings)?)))
            .collect()
    }

    fn ai_finding(&self, name: &str, followed: &FollowedApp, surroundings: &ai::Surroundings) -> Option<AiFinding> {
        let origin = followed.origin()?;
        let relatives = family::relatives_of(name, &self.followed_apps);
        ai::judge(&ai::Subject { history: &followed.history, origin, relatives: &relatives }, surroundings)
    }
}

fn add_seconds(sum: &mut BTreeMap<Usage, u32>, more: &BTreeMap<Usage, u32>) {
    for (usage, seconds) in more {
        let total = sum.entry(*usage).or_default();
        *total = total.saturating_add(*seconds);
    }
}
