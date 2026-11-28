// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use sapiens_domain::{ConnectionBurst, Provenance};
use sapiens_ports::driven::{
    AudioActivity, AudioSource, EnvironmentFacts, EnvironmentSource, FocusSource, InputCounters, InputSource,
    NetworkFeed, ObservedWindow, Pid, ProcessSource, WindowSource,
};

use crate::scenario::{Frame, Scenario};

/// Stands in for the operating system, answering every driven port from a scenario.
///
/// Clone it once per port: the clones share one position in the scenario. Call
/// [`advance`](Self::advance) to move to the next second before each reading.
#[derive(Clone)]
#[allow(missing_debug_implementations)] // Its state is a whole scenario; printing it helps nobody.
pub struct ReplayMachine {
    state: Rc<RefCell<State>>,
}

struct State {
    scenario: Scenario,
    frames: Vec<Frame>,
    /// The second being shown, or `None` before the first `advance`.
    position: Option<usize>,
    /// App names in the order they were first seen; an app's process id is its place here plus one.
    apps: Vec<String>,
    counters: InputCounters,
    /// Whether this second's connections have been handed out already.
    is_drained: bool,
}

impl State {
    fn frame(&self) -> Option<&Frame> {
        self.position.and_then(|position| self.frames.get(position))
    }

    fn pid_of(&mut self, app: &str) -> Pid {
        let place = self.apps.iter().position(|known| known == app).unwrap_or_else(|| {
            self.apps.push(app.to_string());
            self.apps.len() - 1
        });
        // Process ids start at one, as real ones never use zero.
        Pid::try_from(place + 1).unwrap_or(Pid::MAX)
    }
}

impl ReplayMachine {
    pub fn new(scenario: Scenario) -> Self {
        let frames = scenario.frames();
        let state = State {
            scenario,
            frames,
            position: None,
            apps: Vec::new(),
            counters: InputCounters::default(),
            is_drained: false,
        };
        ReplayMachine { state: Rc::new(RefCell::new(state)) }
    }

    /// Moves to the next second. Returns false when the scenario is over.
    pub fn advance(&self) -> bool {
        let mut state = self.state.borrow_mut();
        let next = state.position.map_or(0, |position| position + 1);
        if next >= state.frames.len() {
            return false;
        }
        state.position = Some(next);
        state.is_drained = false;
        let input = state.frames[next].snapshot.input;
        state.counters.keys = state.counters.keys.saturating_add(input.keys);
        state.counters.clicks = state.counters.clicks.saturating_add(input.clicks);
        state.counters.scrolls = state.counters.scrolls.saturating_add(input.scrolls);
        true
    }

    /// Starts the input totals somewhere other than zero, to show that only differences matter.
    #[must_use]
    pub fn with_counters_starting_at(self, start: u32) -> Self {
        self.state.borrow_mut().counters = InputCounters { keys: start, clicks: start, scrolls: start };
        self
    }
}

impl WindowSource for ReplayMachine {
    fn on_screen(&mut self) -> Vec<ObservedWindow> {
        let mut state = self.state.borrow_mut();
        let windows = state.frame().map(|frame| frame.snapshot.windows.clone()).unwrap_or_default();
        windows
            .into_iter()
            .map(|window| ObservedWindow {
                pid: state.pid_of(&window.app),
                owner_name: String::new(),
                width: window.width,
                height: window.height,
                alpha: window.alpha,
                is_normal_level: window.is_normal_level,
                is_hidden_from_capture: window.is_hidden_from_capture,
            })
            .collect()
    }

    fn hidden_from_capture_off_screen(&mut self) -> Vec<ObservedWindow> {
        let mut state = self.state.borrow_mut();
        let apps = state.frame().map(|frame| frame.snapshot.off_screen_hidden_apps.clone()).unwrap_or_default();
        apps.into_iter()
            .map(|app| ObservedWindow {
                pid: state.pid_of(&app),
                owner_name: String::new(),
                width: 400.0,
                height: 300.0,
                alpha: 1.0,
                is_normal_level: false,
                is_hidden_from_capture: true,
            })
            .collect()
    }
}

impl ProcessSource for ReplayMachine {
    fn reset(&mut self) {}

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.state.borrow().frame().map(|frame| frame.snapshot.cpu_by_app.clone()).unwrap_or_default()
    }

    fn app_of(&mut self, pid: Pid) -> Option<String> {
        let state = self.state.borrow();
        let place = usize::try_from(pid.checked_sub(1)?).ok()?;
        state.apps.get(place).cloned()
    }

    fn bundled_apps(&mut self) -> Vec<String> {
        self.state.borrow().frame().map(|frame| frame.snapshot.bundled_apps.clone()).unwrap_or_default()
    }

    fn provenance(&mut self, app: &str) -> Provenance {
        self.state.borrow().scenario.origin_of(app)
    }
}

impl InputSource for ReplayMachine {
    fn counters(&mut self) -> InputCounters {
        self.state.borrow().counters
    }
}

impl AudioSource for ReplayMachine {
    fn activity(&mut self) -> AudioActivity {
        let state = self.state.borrow();
        state
            .frame()
            .map(|frame| AudioActivity {
                recording: frame.snapshot.recording_apps.clone(),
                playing: frame.snapshot.playing_apps.clone(),
            })
            .unwrap_or_default()
    }
}

impl FocusSource for ReplayMachine {
    fn focused_pid(&mut self) -> Option<Pid> {
        let mut state = self.state.borrow_mut();
        let focused = state.frame().and_then(|frame| frame.snapshot.focused_app.clone())?;
        Some(state.pid_of(&focused))
    }
}

impl NetworkFeed for ReplayMachine {
    fn is_receiving(&mut self) -> bool {
        self.state.borrow().frame().is_none_or(|frame| frame.snapshot.is_network_visible)
    }

    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst> {
        let mut state = self.state.borrow_mut();
        if state.is_drained {
            return BTreeMap::new();
        }
        state.is_drained = true;
        state.frame().map(|frame| frame.snapshot.connections.clone()).unwrap_or_default()
    }
}

impl EnvironmentSource for ReplayMachine {
    fn facts(&mut self) -> EnvironmentFacts {
        let state = self.state.borrow();
        state
            .frame()
            .map(|frame| EnvironmentFacts {
                can_read_keyboard_focus: frame.context.can_read_keyboard_focus,
                display_count: frame.context.display_count,
                is_mirrored: frame.context.is_mirrored,
                is_virtual_machine: frame.context.is_virtual_machine,
            })
            .unwrap_or_default()
    }
}
