// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, Report, SecondSnapshot, SessionClosing, SessionContext, SessionOpening, SessionReport, WindowFact,
};
use sapiens_ports::driven::{
    AudioSource, EnvironmentSource, FocusSource, InputCounters, InputSource, NetworkFeed, ObservedWindow,
    ProcessSource, WindowSource,
};
use sapiens_ports::driving::EvidenceSession;

/// One adapter for every driven port.
#[allow(missing_debug_implementations)] // The adapters are the host's; they need not be printable.
pub struct Ports {
    pub processes: Box<dyn ProcessSource>,
    pub windows: Box<dyn WindowSource>,
    pub input: Box<dyn InputSource>,
    pub audio: Box<dyn AudioSource>,
    pub focus: Box<dyn FocusSource>,
    pub network: Box<dyn NetworkFeed>,
    pub environment: Box<dyn EnvironmentSource>,
}

/// Runs a session from the driven ports: each [`tick`](Self::tick) reads every port, puts
/// what it found into one snapshot and hands that to the session. The host decides when a
/// second has passed (a timer on its own main thread) and calls `tick`.
#[allow(missing_debug_implementations)]
pub struct Poller {
    session: Box<dyn EvidenceSession>,
    ports: Ports,
    last_counters: InputCounters,
}

impl Poller {
    pub fn new(session: Box<dyn EvidenceSession>, ports: Ports) -> Self {
        Poller { session, ports, last_counters: InputCounters::default() }
    }

    /// Begins a session: forgets the previous one and takes the starting reading of the input totals.
    pub fn start(&mut self) {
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
        self.last_counters = self.ports.input.counters();
    }

    /// One second: read the ports, judge, and answer the session's questions about origins.
    pub fn tick(&mut self) -> Report {
        let ports = &mut self.ports;
        let is_receiving = ports.network.is_receiving();

        let cpu_by_app = ports.processes.cpu_by_app();
        let on_screen = ports.windows.on_screen();
        let windows = on_screen.iter().map(|window| fact(window, ports.processes.as_mut())).collect();
        let off_screen = ports.windows.hidden_from_capture_off_screen();
        let off_screen_hidden_apps =
            off_screen.iter().map(|window| app_name(window, ports.processes.as_mut())).collect();

        let counters = ports.input.counters();
        let input = counters.since(&self.last_counters);
        self.last_counters = counters;
        let focused_app = ports.focus.focused_pid().and_then(|pid| ports.processes.app_of(pid));
        let sound = ports.audio.activity();

        let snapshot = SecondSnapshot {
            cpu_by_app,
            windows,
            off_screen_hidden_apps,
            focused_app,
            input,
            playing_apps: sound.playing,
            recording_apps: sound.recording,
            connections: ports.network.drain(),
            // Asked last, so it includes every app the lookups above came across.
            bundled_apps: ports.processes.bundled_apps(),
            is_network_visible: is_receiving,
        };
        let facts = ports.environment.facts();
        let context = SessionContext {
            can_read_keyboard_focus: facts.can_read_keyboard_focus,
            display_count: facts.display_count,
            is_mirrored: facts.is_mirrored,
            is_virtual_machine: facts.is_virtual_machine,
        };

        let report = self.session.observe(&snapshot, &context);
        if report.wants_origin.is_empty() {
            return report;
        }
        // The session asks where an app comes from only when a verdict depends on it, and
        // one answer for every app it lists settles the matter.
        let answers = report.wants_origin.iter().map(|app| (app.clone(), ports.processes.provenance(app))).collect();
        self.session.learn(answers)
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
