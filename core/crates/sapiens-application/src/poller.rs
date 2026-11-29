// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, EvidenceThisSecond, SecondSnapshot, SessionClosing, SessionOpening, SessionReport, WindowFact,
};
use sapiens_ports::driven::{
    AudioSource, CameraSource, EnvironmentSource, FocusSource, InputSource, InputTotals, NetworkFeed, ObservedWindow,
    ProcessSource, WindowSource,
};
use sapiens_ports::driving::EvidenceSession;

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
    session: Box<dyn EvidenceSession>,
    ports: Ports,
    last_totals: InputTotals,
}

impl Poller {
    pub fn new(session: Box<dyn EvidenceSession>, ports: Ports) -> Self {
        Poller { session, ports, last_totals: InputTotals::default() }
    }

    pub fn begin(&mut self, opening: SessionOpening) {
        self.session.begin(opening);
        self.take_the_starting_readings();
    }

    /// # Errors
    /// Refuses when no session was begun, and while the origin of an app the rules follow is wanted.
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
        let off_screen = ports.windows.off_screen_hidden_from_capture();
        let apps_of_off_screen_windows_hidden_from_capture =
            off_screen.iter().map(|window| app_name(window, ports.processes.as_mut())).collect();

        let totals = ports.input.totals();
        let input = totals.since(&self.last_totals);
        self.last_totals = totals;
        let focus = ports.focus.focus();
        let focused_app = focus.pid.and_then(|pid| ports.processes.app_of(pid));
        let sound = ports.audio.activity();
        let cameras = ports.cameras.cameras();

        let connections = ports.network.drain();
        let snapshot = SecondSnapshot {
            cpu_by_app,
            windows,
            apps_of_off_screen_windows_hidden_from_capture,
            focused_app,
            seconds_since_the_last_input: focus.seconds_since_the_last_input,
            input,
            playing_apps: sound.playing,
            microphone_apps: sound.using_microphone,
            microphone_devices: sound.microphone_devices,
            cameras,
            connections,
            is_network_visible,
        };
        let environment = ports.environment.facts();

        let evidence = self.session.observe(&snapshot, &environment);
        if evidence.origins_wanted.is_empty() {
            return evidence;
        }
        let origin_of_every_app_asked_about =
            evidence.origins_wanted.iter().map(|app| (app.clone(), ports.processes.origin_of(app))).collect();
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
