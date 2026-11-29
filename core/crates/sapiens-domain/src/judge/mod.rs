// SPDX-License-Identifier: AGPL-3.0-only
mod ai;
mod blind_spots;
mod conclusion;
#[cfg(test)]
mod examples;
mod family;
mod focus;
mod forgotten;
mod history;
mod input;
mod reaction;
mod sample;
mod standing;
mod timeline;
mod usage;

use std::collections::BTreeMap;

use crate::evidence::{AiFinding, AppEvidence, EvidenceThisSecond, Usage, UsageSeconds};
use crate::observation_level::ObservationLevel;
use crate::origin::Origin;
use crate::snapshot::{Environment, SecondSnapshot};

pub use blind_spots::not_covered_by_the_machine;
use blind_spots::BlindSpots;

use forgotten::ForgottenApp;
use history::{keep_newest, History, HISTORY_SECONDS};
use input::InputSecond;
use sample::Sample;
use timeline::FocusTimeline;

#[derive(Debug, Default)]
pub struct EvidenceJudge {
    history: BTreeMap<String, History>,
    recent_input: Vec<InputSecond>,
    origins: BTreeMap<String, Origin>,
    seconds_observed: u64,
    blind_spots: BlindSpots,
    timeline: FocusTimeline,
    is_part_of_the_operating_system_by_app: BTreeMap<String, bool>,
    forgotten_apps: BTreeMap<String, ForgottenApp>,
    seconds_before_the_rules_restarted: Option<u64>,
}

impl EvidenceJudge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn at(level: ObservationLevel) -> Self {
        EvidenceJudge { blind_spots: BlindSpots::at(level), ..Self::default() }
    }

    #[must_use]
    pub fn restarted(&self) -> Self {
        EvidenceJudge {
            seconds_before_the_rules_restarted: Some(self.seconds_since_the_session_began()),
            blind_spots: self.blind_spots.restarted(),
            ..Self::new()
        }
    }

    pub fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        self.blind_spots.record(environment, snapshot.is_network_visible);
        self.timeline.record(focus::app_in_focus(snapshot), self.seconds_since_the_session_began());
        self.seconds_observed = self.seconds_observed.saturating_add(1);
        self.record(snapshot, environment);
        self.evidence_this_second()
    }

    pub fn learn(&mut self, origins: impl IntoIterator<Item = (String, Origin)>) -> EvidenceThisSecond {
        for (app, origin) in origins {
            let Some(history) = self.history.get(&app) else { continue };
            let is_part = self.is_part_of_the_operating_system_by_app.entry(app.clone()).or_insert(true);
            *is_part &= origin.is_part_of_the_operating_system;
            if history.bears_on_ai() {
                self.origins.insert(app, origin);
            }
        }
        self.evidence_this_second()
    }

    fn seconds_since_the_session_began(&self) -> u64 {
        self.seconds_before_the_rules_restarted.unwrap_or(0).saturating_add(self.seconds_observed)
    }

    fn record(&mut self, snapshot: &SecondSnapshot, environment: &Environment) {
        self.recent_input.push(InputSecond::of(snapshot));
        keep_newest(&mut self.recent_input, HISTORY_SECONDS);

        let samples = sample::per_app(snapshot, environment);
        for (app, sample) in &samples {
            let is_already_followed = self.history.contains_key(app);
            if is_already_followed || sample.shows_any_activity() {
                self.history
                    .entry(app.clone())
                    .or_insert_with(|| History::of(app))
                    .push(sample.clone(), self.seconds_observed);
            }
        }
        for (app, history) in &mut self.history {
            if !samples.contains_key(app) {
                history.push(Sample::default(), self.seconds_observed);
            }
            if let Some(burst) = snapshot.connections.get(app) {
                history.remember_destinations(&burst.destinations);
            }
        }
        self.forget_quiet_apps_keeping_their_seconds();
        self.origins.retain(|app, _| self.history.contains_key(app));
        self.is_part_of_the_operating_system_by_app.retain(|app, _| self.history.contains_key(app));

        for (app, history) in &mut self.history {
            let reaction = reaction::describe(app, &history.samples, &self.recent_input);
            let reacts_to_input = reaction.is_some();
            let standing = usage::judge(history, reaction, snapshot.is_network_visible);
            history.settle(standing, reacts_to_input);
        }
    }

    fn forget_quiet_apps_keeping_their_seconds(&mut self) {
        let forgettable: Vec<String> =
            self.history.iter().filter(|(_, history)| history.is_forgettable()).map(|(app, _)| app.clone()).collect();
        for app in forgettable {
            if let Some(history) = self.history.remove(&app) {
                let is_part_of_the_operating_system = self.is_part_of_the_operating_system(&app);
                ForgottenApp::keep(
                    &mut self.forgotten_apps,
                    app,
                    &history.seconds_by_usage,
                    is_part_of_the_operating_system,
                );
            }
        }
    }

    fn evidence_this_second(&self) -> EvidenceThisSecond {
        let origins_wanted = self.origins_wanted();
        let mut findings =
            if origins_wanted.is_empty() { self.ai_findings(ai::Moment::WhileTheSessionRuns) } else { BTreeMap::new() };
        let mut apps: Vec<AppEvidence> = self
            .history
            .iter()
            .filter_map(|(name, history)| {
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
        let rules_restarted = self.seconds_before_the_rules_restarted.map(blind_spots::the_rules_restarted_right_now);
        let not_covered = rules_restarted.into_iter().chain(self.blind_spots.right_now()).collect();
        EvidenceThisSecond { apps, not_covered, origins_wanted }
    }

    fn origins_wanted(&self) -> Vec<String> {
        self.history
            .iter()
            .filter(|(app, history)| {
                let is_part_of_the_operating_system_known =
                    self.is_part_of_the_operating_system_by_app.contains_key(*app);
                !is_part_of_the_operating_system_known || (history.bears_on_ai() && !self.origins.contains_key(*app))
            })
            .map(|(app, _)| app.clone())
            .collect()
    }

    fn is_part_of_the_operating_system(&self, app: &str) -> bool {
        self.is_part_of_the_operating_system_by_app.get(app).copied().unwrap_or(false)
    }

    fn ai_findings(&self, moment: ai::Moment) -> BTreeMap<&str, AiFinding> {
        let local_model_runtimes: Vec<&str> = self
            .history
            .iter()
            .filter(|(_, history)| history.is_named_local_runtime)
            .map(|(app, _)| app.as_str())
            .collect();
        let surroundings = ai::Surroundings {
            seconds_observed: self.seconds_observed,
            local_model_runtimes: &local_model_runtimes,
            moment,
        };
        self.history
            .iter()
            .filter_map(|(name, history)| Some((name.as_str(), self.ai_finding(name, history, &surroundings)?)))
            .collect()
    }

    fn ai_finding(&self, name: &str, history: &History, surroundings: &ai::Surroundings) -> Option<AiFinding> {
        let origin = self.origins.get(name)?;
        let relatives = family::relatives_of(name, &self.origins, &self.history);
        ai::judge(&ai::Subject { history, origin, relatives: &relatives }, surroundings)
    }
}

fn add_seconds(sum: &mut BTreeMap<Usage, u32>, more: &BTreeMap<Usage, u32>) {
    for (usage, seconds) in more {
        let total = sum.entry(*usage).or_default();
        *total = total.saturating_add(*seconds);
    }
}
