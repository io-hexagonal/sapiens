// SPDX-License-Identifier: AGPL-3.0-only

//! Judges whether each app is being used, and whether it looks like AI tooling, by combining
//! evidence from several surfaces.
//!
//! Think of every app as a small tree. Its leaves are the surfaces an app can touch:
//! display, focus and input, processor, network, audio, microphone. One leaf alone says
//! little (a window can sit open all day; a connection can be a background sync). Read
//! together they say more: a window in front that is busy and playing audio with no typing
//! looks like watching; processor and network activity with no window looks like background
//! work; activity that rises whenever you type, in an app you are not typing into, looks
//! like something reacting to your input.
//!
//! The work is split by question:
//!
//! * [`sample`]: what did each app do this second?
//! * [`input`]: where did the user's input go?
//! * [`history`]: what has each app done all session?
//! * [`usage`]: how is the app being used (the assessment, its flags and its six leaves)?
//! * [`reaction`]: does its activity follow the user's input?
//! * [`family`]: which apps started which?
//! * [`ai`]: does it look like AI tooling, and how sure are we?
//! * [`blind_spots`]: what could not be seen at all?
//!
//! Apps are told apart by name, as the host reports it. Two different programs that share a
//! name share a record; a host that can tell them apart should give them different names.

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

use history::{keep_newest, History, HISTORY_LENGTH};
use input::InputSecond;
use sample::Sample;
use timeline::FocusTimeline;

/// Keeps the history of a session and judges it. Create one per session, or call [`reset`](Self::reset).
#[derive(Debug, Default)]
pub struct EvidenceJudge {
    history: BTreeMap<String, History>,
    /// Where the user's input went in each of the last seconds.
    input: Vec<InputSecond>,
    /// Where apps come from, as far as the host has said. Kept only for apps that are asked about.
    origins: BTreeMap<String, Provenance>,
    /// How many seconds have been observed this session.
    now: u64,
    blind_spots: BlindSpots,
    timeline: FocusTimeline,
    seconds_by_assessment_of_forgotten_apps: BTreeMap<String, BTreeMap<Assessment, u32>>,
}

impl EvidenceJudge {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets everything: call when a session begins.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Takes in one second of observations and returns the verdict for every app.
    ///
    /// When the report lists apps under `wants_origin`, every AI verdict is being withheld
    /// until [`learn`](Self::learn) says where those apps come from.
    pub fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report {
        self.blind_spots.record(context, snapshot.is_network_visible);
        self.timeline.record(snapshot.focused_app.as_deref(), self.now);
        self.now = self.now.saturating_add(1);
        self.record(snapshot);
        self.report()
    }

    /// Records where apps come from and returns the verdicts again with that taken into
    /// account. Nothing is counted twice: only [`observe`](Self::observe) moves time forward.
    /// Answers about apps that were not asked about are ignored.
    pub fn learn(&mut self, origins: impl IntoIterator<Item = (String, Provenance)>) -> Report {
        let history = &self.history;
        let is_asked_about = |app: &String| history.get(app).is_some_and(History::bears_on_ai);
        self.origins.extend(origins.into_iter().filter(|(app, _)| is_asked_about(app)));
        self.report()
    }

    /// Adds one second to the history and works out how each app stands.
    fn record(&mut self, snapshot: &SecondSnapshot) {
        self.input.push(InputSecond::of(snapshot));
        keep_newest(&mut self.input, HISTORY_LENGTH);

        let samples = sample::per_app(snapshot);
        // A quiet app only gets a history once it shows evidence.
        for (app, sample) in &samples {
            if self.history.contains_key(app) || sample.has_evidence() {
                self.history.entry(app.clone()).or_insert_with(|| History::of(app)).push(sample.clone(), self.now);
            }
        }
        for (app, history) in &mut self.history {
            if !samples.contains_key(app) {
                history.push(Sample::default(), self.now);
            }
            if let Some(burst) = snapshot.connections.get(app) {
                history.remember_destinations(&burst.hosts);
            }
            history.is_bundled |= snapshot.bundled_apps.contains(app);
        }
        self.forget_quiet_apps_keeping_their_seconds();
        self.origins.retain(|app, _| self.history.contains_key(app));

        for (app, history) in &mut self.history {
            let reaction = reaction::describe(app, &history.samples, &self.input);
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
                add_seconds(kept, &history.totals);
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
                    totals: totals(&history.totals),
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
        let local_runtimes: Vec<&str> = self
            .history
            .iter()
            .filter(|(_, history)| history.is_named_local_runtime)
            .map(|(app, _)| app.as_str())
            .collect();
        let session = ai::Session { now: self.now, local_runtimes: &local_runtimes, read };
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
