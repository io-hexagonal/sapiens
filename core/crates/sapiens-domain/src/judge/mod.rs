// SPDX-License-Identifier: AGPL-3.0-only
mod ai;
mod blind_spots;
mod conclusion;
mod family;
mod history;
mod input;
mod reaction;
mod sample;
mod standing;
mod timeline;
mod usage;

use std::collections::BTreeMap;

use crate::evidence::{AiFinding, AppEvidence, Assessment, Report, TotalSeconds};
use crate::provenance::Provenance;
use crate::snapshot::{SecondSnapshot, SessionContext};

use blind_spots::BlindSpots;

use history::{keep_newest, History, HISTORY_SECONDS};
use input::InputSecond;
use sample::Sample;
use timeline::FocusTimeline;

#[derive(Debug, Default)]
pub struct EvidenceJudge {
    history: BTreeMap<String, History>,
    recent_input: Vec<InputSecond>,
    origins: BTreeMap<String, Provenance>,
    seconds_observed: u64,
    blind_spots: BlindSpots,
    timeline: FocusTimeline,
    seconds_by_assessment_of_forgotten_apps: BTreeMap<String, BTreeMap<Assessment, u32>>,
}

impl EvidenceJudge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report {
        self.blind_spots.record(context, snapshot.is_network_visible);
        self.timeline.record(snapshot.focused_app.as_deref(), self.seconds_observed);
        self.seconds_observed = self.seconds_observed.saturating_add(1);
        self.record(snapshot);
        self.report()
    }

    pub fn learn(&mut self, origins: impl IntoIterator<Item = (String, Provenance)>) -> Report {
        let history = &self.history;
        let is_asked_about = |app: &String| history.get(app).is_some_and(History::bears_on_ai);
        self.origins.extend(origins.into_iter().filter(|(app, _)| is_asked_about(app)));
        self.report()
    }

    fn record(&mut self, snapshot: &SecondSnapshot) {
        self.recent_input.push(InputSecond::of(snapshot));
        keep_newest(&mut self.recent_input, HISTORY_SECONDS);

        let samples = sample::per_app(snapshot);
        for (app, sample) in &samples {
            let is_already_followed = self.history.contains_key(app);
            if is_already_followed || sample.has_evidence() {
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
                history.remember_destinations(&burst.hosts);
            }
            history.is_bundled |= snapshot.bundled_apps.contains(app);
        }
        self.forget_quiet_apps_keeping_their_seconds();
        self.origins.retain(|app, _| self.history.contains_key(app));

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
                let kept = self.seconds_by_assessment_of_forgotten_apps.entry(app).or_default();
                add_seconds(kept, &history.seconds_by_assessment);
            }
        }
    }

    fn report(&self) -> Report {
        let wants_origin = self.apps_whose_origin_is_wanted();
        let mut findings =
            if wants_origin.is_empty() { self.ai_findings(ai::Read::WhileTheSessionRuns) } else { BTreeMap::new() };
        let mut apps: Vec<AppEvidence> = self
            .history
            .iter()
            .filter_map(|(name, history)| {
                let standing = history.standing.as_ref()?;
                Some(AppEvidence {
                    name: name.clone(),
                    is_bundled_app: history.is_bundled,
                    assessment: standing.assessment,
                    assessment_label: standing.assessment.label().to_string(),
                    reason: standing.reason.clone(),
                    flags: standing.flags.clone(),
                    ai: findings.remove(name.as_str()),
                    leaves: standing.leaves.clone(),
                    totals: totals(&history.seconds_by_assessment),
                    is_user_facing: standing.is_user_facing,
                })
            })
            .collect();
        apps.sort_by_cached_key(|app| (app.assessment, app.name.to_lowercase()));
        Report { apps, not_covered: self.blind_spots.right_now(), wants_origin }
    }

    fn apps_whose_origin_is_wanted(&self) -> Vec<String> {
        self.history
            .iter()
            .filter(|(app, history)| history.bears_on_ai() && !self.origins.contains_key(*app))
            .map(|(app, _)| app.clone())
            .collect()
    }

    fn ai_findings(&self, read: ai::Read) -> BTreeMap<&str, AiFinding> {
        let local_model_runtimes: Vec<&str> = self
            .history
            .iter()
            .filter(|(_, history)| history.is_named_local_runtime)
            .map(|(app, _)| app.as_str())
            .collect();
        let session =
            ai::Session { seconds_observed: self.seconds_observed, local_model_runtimes: &local_model_runtimes, read };
        self.history
            .iter()
            .filter_map(|(name, history)| Some((name.as_str(), self.ai_finding(name, history, &session)?)))
            .collect()
    }

    fn ai_finding(&self, name: &str, seen: &History, session: &ai::Session) -> Option<AiFinding> {
        let origin = self.origins.get(name)?;
        let relatives = family::relatives_of(name, &self.origins, &self.history);
        ai::judge(&ai::Subject { seen, origin, relatives: &relatives }, session)
    }
}

fn totals(seconds_by_assessment: &BTreeMap<Assessment, u32>) -> Vec<TotalSeconds> {
    seconds_by_assessment
        .iter()
        .map(|(assessment, seconds)| TotalSeconds {
            assessment: *assessment,
            label: assessment.label().to_string(),
            seconds: *seconds,
        })
        .collect()
}

fn add_seconds(sum: &mut BTreeMap<Assessment, u32>, more: &BTreeMap<Assessment, u32>) {
    for (assessment, seconds) in more {
        let total = sum.entry(*assessment).or_default();
        *total = total.saturating_add(*seconds);
    }
}
