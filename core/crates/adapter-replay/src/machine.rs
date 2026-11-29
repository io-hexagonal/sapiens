// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use sapiens_domain::{Camera, ConnectionBurst, Environment, Origin};
use sapiens_ports::driven::{
    AudioActivity, AudioSource, CameraSource, EnvironmentSource, Focus, FocusSource, InputSource, InputTotals,
    NetworkFeed, ObservedWindow, Pid, ProcessSource, WindowSource,
};

use crate::scenario::{origin_as_told, Frame, Scenario};

const FIRST_PROCESS_ID: usize = 1;

#[derive(Clone)]
#[expect(missing_debug_implementations, reason = "its state is every frame of a scenario, which nothing prints")]
pub struct ReplayMachine {
    state: Rc<RefCell<State>>,
}

struct State {
    origins: BTreeMap<String, Origin>,
    frames: Vec<Frame>,
    second_shown: Option<usize>,
    apps_in_order_first_seen: Vec<String>,
    totals: InputTotals,
    has_drained_this_second: bool,
}

impl State {
    fn frame(&self) -> Option<&Frame> {
        self.second_shown.and_then(|second| self.frames.get(second))
    }

    fn pid_of(&mut self, app: &str) -> Pid {
        let place = self.apps_in_order_first_seen.iter().position(|known| known == app).unwrap_or_else(|| {
            self.apps_in_order_first_seen.push(app.to_string());
            self.apps_in_order_first_seen.len() - 1
        });
        Pid::try_from(place + FIRST_PROCESS_ID).unwrap_or(Pid::MAX)
    }

    fn place_of(pid: Pid) -> Option<usize> {
        usize::try_from(pid).ok()?.checked_sub(FIRST_PROCESS_ID)
    }
}

fn window_known_only_by_its_app(pid: Pid) -> ObservedWindow {
    ObservedWindow {
        pid,
        owner_name: String::new(),
        width: 400.0,
        height: 300.0,
        alpha: 1.0,
        is_normal_level: false,
        is_hidden_from_capture: true,
    }
}

impl ReplayMachine {
    pub fn new(scenario: &Scenario) -> Self {
        let state = State {
            origins: scenario.origins.clone(),
            frames: scenario.frames(),
            second_shown: None,
            apps_in_order_first_seen: Vec::new(),
            totals: InputTotals::default(),
            has_drained_this_second: false,
        };
        ReplayMachine { state: Rc::new(RefCell::new(state)) }
    }

    pub fn advance(&self) -> bool {
        let mut state = self.state.borrow_mut();
        let next = state.second_shown.map_or(0, |second| second + 1);
        if next >= state.frames.len() {
            return false;
        }
        state.second_shown = Some(next);
        state.has_drained_this_second = false;
        let input = state.frames[next].snapshot.input;
        state.totals.keys = state.totals.keys.saturating_add(input.keys);
        state.totals.clicks = state.totals.clicks.saturating_add(input.clicks);
        state.totals.scrolls = state.totals.scrolls.saturating_add(input.scrolls);
        true
    }

    #[must_use]
    pub fn with_totals_starting_at(self, start: u32) -> Self {
        self.state.borrow_mut().totals = InputTotals { keys: start, clicks: start, scrolls: start };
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

    fn off_screen_hidden_from_capture(&mut self) -> Vec<ObservedWindow> {
        let mut state = self.state.borrow_mut();
        let apps = state
            .frame()
            .map(|frame| frame.snapshot.apps_of_off_screen_windows_hidden_from_capture.clone())
            .unwrap_or_default();
        apps.into_iter().map(|app| window_known_only_by_its_app(state.pid_of(&app))).collect()
    }
}

impl ProcessSource for ReplayMachine {
    fn reset(&mut self) {}

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.state.borrow().frame().map(|frame| frame.snapshot.cpu_by_app.clone()).unwrap_or_default()
    }

    fn app_of(&mut self, pid: Pid) -> Option<String> {
        self.state.borrow().apps_in_order_first_seen.get(State::place_of(pid)?).cloned()
    }

    fn origin_of(&mut self, app: &str) -> Origin {
        origin_as_told(&self.state.borrow().origins, app)
    }
}

impl InputSource for ReplayMachine {
    fn totals(&mut self) -> InputTotals {
        self.state.borrow().totals
    }
}

impl AudioSource for ReplayMachine {
    fn activity(&mut self) -> AudioActivity {
        let state = self.state.borrow();
        state
            .frame()
            .map(|frame| AudioActivity {
                using_microphone: frame.snapshot.microphone_apps.clone(),
                sound_inputs: frame.snapshot.sound_inputs.clone(),
                playing: frame.snapshot.playing_apps.clone(),
            })
            .unwrap_or_default()
    }
}

impl CameraSource for ReplayMachine {
    fn cameras(&mut self) -> Vec<Camera> {
        self.state.borrow().frame().map(|frame| frame.snapshot.cameras.clone()).unwrap_or_default()
    }
}

impl FocusSource for ReplayMachine {
    fn focus(&mut self) -> Focus {
        let mut state = self.state.borrow_mut();
        let Some(snapshot) = state.frame().map(|frame| &frame.snapshot) else { return Focus::default() };
        let seconds_since_the_last_input = snapshot.seconds_since_the_last_input;
        let focused_app = snapshot.focused_app.clone();
        Focus { pid: focused_app.map(|app| state.pid_of(&app)), seconds_since_the_last_input }
    }
}

impl NetworkFeed for ReplayMachine {
    fn is_network_visible(&mut self) -> bool {
        self.state.borrow().frame().is_none_or(|frame| frame.snapshot.is_network_visible)
    }

    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst> {
        let mut state = self.state.borrow_mut();
        if state.has_drained_this_second {
            return BTreeMap::new();
        }
        state.has_drained_this_second = true;
        state.frame().map(|frame| frame.snapshot.connections.clone()).unwrap_or_default()
    }
}

impl EnvironmentSource for ReplayMachine {
    fn facts(&mut self) -> Environment {
        self.state
            .borrow()
            .frame()
            .map_or_else(Environment::with_nothing_out_of_view, |frame| frame.environment.clone())
    }
}
