// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, EvidenceThisSecond, SecondSnapshot, SessionClosing, SessionOpening, SessionReport, WindowFact,
};
use sapiens_ports::driven::{
    AudioSource, EnvironmentSource, FocusSource, InputSource, InputTotals, NetworkFeed, ObservedWindow, ProcessSource,
    WindowSource,
};
use sapiens_ports::driving::EvidenceSession;

#[expect(missing_debug_implementations)]
pub struct Ports {
    pub processes: Box<dyn ProcessSource>,
    pub windows: Box<dyn WindowSource>,
    pub input: Box<dyn InputSource>,
    pub audio: Box<dyn AudioSource>,
    pub focus: Box<dyn FocusSource>,
    pub network: Box<dyn NetworkFeed>,
    pub environment: Box<dyn EnvironmentSource>,
}

#[expect(missing_debug_implementations)]
pub struct Poller {
    session: Box<dyn EvidenceSession>,
    ports: Ports,
    last_totals: InputTotals,
}

impl Poller {
    pub fn new(session: Box<dyn EvidenceSession>, ports: Ports) -> Self {
        Poller { session, ports, last_totals: InputTotals::default() }
    }

    pub fn start_without_an_opening(&mut self) {
        self.session.reset();
        self.take_the_starting_readings();
    }

    pub fn begin(&mut self, opening: SessionOpening) {
        self.session.begin(opening);
        self.take_the_starting_readings();
    }

    /// # Errors
    /// Refuses when no session was begun, and while the origin of an app that bears on a finding is wanted.
    pub fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        self.session.conclude(closing)
    }

    fn take_the_starting_readings(&mut self) {
        self.ports.processes.reset();
        self.ports.network.drain();
        self.last_totals = self.ports.input.totals();
    }

    pub fn tick(&mut self) -> EvidenceThisSecond {
        let ports = &mut self.ports;
        let is_network_visible = ports.network.is_network_visible();

        let cpu_by_app = ports.processes.cpu_by_app();
        let on_screen = ports.windows.on_screen();
        let windows = on_screen.iter().map(|window| fact(window, ports.processes.as_mut())).collect();
        let off_screen = ports.windows.hidden_from_capture_off_screen();
        let off_screen_hidden_apps =
            off_screen.iter().map(|window| app_name(window, ports.processes.as_mut())).collect();

        let totals = ports.input.totals();
        let input = totals.since(&self.last_totals);
        self.last_totals = totals;
        let focused_app = ports.focus.focused_pid().and_then(|pid| ports.processes.app_of(pid));
        let sound = ports.audio.activity();

        let connections = ports.network.drain();
        let bundled_apps_after_every_app_lookup = ports.processes.bundled_apps();
        let snapshot = SecondSnapshot {
            cpu_by_app,
            windows,
            off_screen_hidden_apps,
            focused_app,
            input,
            playing_apps: sound.playing,
            recording_apps: sound.using_microphone,
            connections,
            bundled_apps: bundled_apps_after_every_app_lookup,
            is_network_visible,
        };
        let environment = ports.environment.facts();

        let evidence = self.session.observe(&snapshot, &environment);
        if evidence.wants_origin.is_empty() {
            return evidence;
        }
        let origin_of_every_app_asked_about =
            evidence.wants_origin.iter().map(|app| (app.clone(), ports.processes.origin_of(app))).collect();
        self.session.learn(origin_of_every_app_asked_about)
    }
}

fn app_name(window: &ObservedWindow, processes: &mut dyn ProcessSource) -> String {
    processes.app_of(window.pid).unwrap_or_else(|| window.owner_name.clone())
}

fn fact(window: &ObservedWindow, processes: &mut dyn ProcessSource) -> WindowFact {
    WindowFact {
        app: app_name(window, processes),
        width: window.width,
        height: window.height,
        alpha: window.alpha,
        is_normal_level: window.is_normal_level,
        is_hidden_from_capture: window.is_hidden_from_capture,
    }
}
