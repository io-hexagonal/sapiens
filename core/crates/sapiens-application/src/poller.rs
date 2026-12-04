// SPDX-License-Identifier: AGPL-3.0-only
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

use sapiens_domain::{
    ConcludeRefusal, Environment, EvidenceThisSecond, Origin, OriginsWanted, RulesFailedAgain, SecondSnapshot,
    SessionClosing, SessionOpening, SessionReport,
};
use sapiens_ports::driven::{
    AudioSource, CameraSource, EnvironmentSource, FocusSource, InputSource, InputTotals, NetworkFeed, ProcessSource,
    WindowSource,
};
use sapiens_ports::driving::EvidenceSession;

use crate::seconds_not_observed::SecondsNotObserved;
use crate::session_that_outlives_its_rules::SessionThatOutlivesItsRules;

#[expect(missing_debug_implementations, reason = "a port is a trait object, which is not asked to be printable")]
pub struct Ports {
    pub processes: Box<dyn ProcessSource>,
    pub windows: Box<dyn WindowSource>,
    pub input: Box<dyn InputSource>,
    pub audio: Box<dyn AudioSource>,
    pub cameras: Box<dyn CameraSource>,
    pub focus: Box<dyn FocusSource>,
    pub network: Box<dyn NetworkFeed>,
    pub environment: Box<dyn EnvironmentSource>,
}

#[expect(missing_debug_implementations, reason = "it holds ports, which are not printable")]
pub struct Poller {
    session: SessionThatOutlivesItsRules,
    ports: Ports,
    last_totals: InputTotals,
    seconds_not_observed: SecondsNotObserved,
    evidence_of_the_last_second_shown: EvidenceThisSecond,
}

impl Poller {
    pub fn new(rules: Box<dyn EvidenceSession>, ports: Ports) -> Self {
        Poller {
            session: SessionThatOutlivesItsRules::around(rules),
            ports,
            last_totals: InputTotals::default(),
            seconds_not_observed: SecondsNotObserved::default(),
            evidence_of_the_last_second_shown: EvidenceThisSecond::default(),
        }
    }

    /// # Errors
    /// Refuses when the rules fail to begin the session again after they were restarted, so the host starts none.
    pub fn begin(&mut self, opening: SessionOpening, time_it_has_run: Duration) -> Result<(), RulesFailedAgain> {
        catch_unwind(AssertUnwindSafe(|| self.session.begin(opening))).map_err(|_| RulesFailedAgain)?;
        self.seconds_not_observed = SecondsNotObserved::since_observing_began_at(time_it_has_run);
        self.evidence_of_the_last_second_shown = EvidenceThisSecond::default();
        let _ = catch_unwind(AssertUnwindSafe(|| self.take_the_starting_readings()));
        Ok(())
    }

    /// # Errors
    /// Refuses when no session was begun, and when the rules fail again after they were restarted.
    pub fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        let apps = match self.session.conclude(closing.clone()) {
            Err(ConcludeRefusal::OriginsWanted(OriginsWanted(apps))) => apps,
            outcome => return outcome,
        };
        let origins = apps.iter().map(|app| (app.clone(), self.origin_or_unknown(app))).collect();
        let _ = catch_unwind(AssertUnwindSafe(|| self.session.learn(origins)));
        self.session.conclude(closing)
    }

    fn origin_or_unknown(&mut self, app: &str) -> Origin {
        let mut read = || catch_unwind(AssertUnwindSafe(|| self.ports.processes.origin_of(app)));
        read().or_else(|_| read()).unwrap_or_default()
    }

    fn take_the_starting_readings(&mut self) {
        self.ports.processes.reset();
        self.ports.network.drain();
        self.last_totals = self.ports.input.totals();
    }

    pub fn tick(&mut self, time_it_has_run: Duration) -> EvidenceThisSecond {
        let seconds_not_observed_before_this_one =
            self.seconds_not_observed.before_a_second_observed_at(time_it_has_run);
        let Ok((snapshot, environment)) =
            catch_unwind(AssertUnwindSafe(|| self.read_the_ports(seconds_not_observed_before_this_one)))
        else {
            return self.the_second_was_not_shown(seconds_not_observed_before_this_one);
        };
        let Ok(evidence) = catch_unwind(AssertUnwindSafe(|| self.session.observe(&snapshot, &environment))) else {
            return self.the_second_was_not_shown(seconds_not_observed_before_this_one);
        };
        if evidence.origins_wanted.is_empty() {
            return self.shown(evidence);
        }
        let Ok(origin_of_every_app_asked_about) =
            catch_unwind(AssertUnwindSafe(|| self.origin_of_every_app_in(&evidence.origins_wanted)))
        else {
            return self.shown(evidence);
        };
        match catch_unwind(AssertUnwindSafe(|| self.session.learn(origin_of_every_app_asked_about))) {
            Ok(evidence) => self.shown(evidence),
            Err(_) => self.evidence_of_the_last_second_shown.clone(),
        }
    }

    fn read_the_ports(&mut self, seconds_not_observed_before_this_one: u32) -> (SecondSnapshot, Environment) {
        let ports = &mut self.ports;
        let is_network_visible = ports.network.is_network_visible();

        let cpu_by_app = ports.processes.cpu_by_app();
        let windows = ports.windows.windows();

        let totals = ports.input.totals();
        let input = totals.since(&self.last_totals);
        self.last_totals = totals;
        let focus = ports.focus.focus();
        let sound = ports.audio.activity();
        let cameras = ports.cameras.cameras();

        let connections = ports.network.drain();
        let snapshot = SecondSnapshot {
            cpu_by_app,
            windows: windows.on_screen_front_to_back,
            apps_of_off_screen_windows_hidden_from_capture: windows.apps_of_off_screen_windows_hidden_from_capture,
            focused_app: focus.app,
            seconds_since_the_last_input: focus.seconds_since_the_last_input,
            input,
            playing_apps: sound.playing,
            microphone_apps: sound.using_microphone,
            sound_inputs: sound.sound_inputs,
            cameras,
            connections: connections.by_app,
            connections_of_programs_that_could_not_be_named: connections.of_programs_that_could_not_be_named,
            seconds_not_observed_before_this_one,
            is_network_visible,
        };
        (snapshot, ports.environment.facts())
    }

    fn origin_of_every_app_in(&mut self, apps: &[String]) -> Vec<(String, Origin)> {
        apps.iter().map(|app| (app.clone(), self.ports.processes.origin_of(app))).collect()
    }

    fn shown(&mut self, evidence: EvidenceThisSecond) -> EvidenceThisSecond {
        self.evidence_of_the_last_second_shown.clone_from(&evidence);
        evidence
    }

    fn the_second_was_not_shown(&mut self, seconds_not_observed_before_it: u32) -> EvidenceThisSecond {
        self.seconds_not_observed.the_second_was_not_shown(seconds_not_observed_before_it);
        self.evidence_of_the_last_second_shown.clone()
    }
}
