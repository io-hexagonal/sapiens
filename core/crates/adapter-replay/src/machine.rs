// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use sapiens_domain::{Camera, Environment, Origin};
use sapiens_ports::driven::{
    AudioActivity, AudioSource, CameraSource, Connections, EnvironmentSource, Focus, FocusSource, InputSource,
    InputTotals, NetworkFeed, ProcessSource, WindowSource, WindowsThisSecond,
};

use crate::scenario::{origin_as_told, Frame, Scenario};

#[derive(Clone)]
#[expect(missing_debug_implementations, reason = "its state is every frame of a scenario, which nothing prints")]
pub struct ReplayMachine {
    state: Rc<RefCell<State>>,
}

struct State {
    origins: BTreeMap<String, Origin>,
    frames: Vec<Frame>,
    second_shown: Option<usize>,
    totals: InputTotals,
    seconds_it_has_run: u64,
    has_drained_this_second: bool,
}

impl State {
    fn frame(&self) -> Option<&Frame> {
        self.second_shown.and_then(|second| self.frames.get(second))
    }
}

impl ReplayMachine {
    pub fn new(scenario: &Scenario) -> Self {
        let state = State {
            origins: scenario.origins.clone(),
            frames: scenario.frames(),
            second_shown: None,
            totals: InputTotals::default(),
            seconds_it_has_run: 0,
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
        if next > 0 {
            let seconds_not_observed = u64::from(state.frames[next].snapshot.seconds_not_observed_before_this_one);
            state.seconds_it_has_run = state.seconds_it_has_run.saturating_add(seconds_not_observed).saturating_add(1);
        }
        state.second_shown = Some(next);
        state.has_drained_this_second = false;
        let input = state.frames[next].snapshot.input;
        state.totals.keys = state.totals.keys.saturating_add(input.keys);
        state.totals.clicks = state.totals.clicks.saturating_add(input.clicks);
        state.totals.scrolls = state.totals.scrolls.saturating_add(input.scrolls);
        true
    }

    pub fn time_it_has_run(&self) -> Duration {
        Duration::from_secs(self.state.borrow().seconds_it_has_run)
    }

    #[must_use]
    pub fn with_totals_starting_at(self, start: u32) -> Self {
        self.state.borrow_mut().totals = InputTotals { keys: start, clicks: start, scrolls: start };
        self
    }
}

impl WindowSource for ReplayMachine {
    fn windows(&mut self) -> WindowsThisSecond {
        let state = self.state.borrow();
        let Some(snapshot) = state.frame().map(|frame| &frame.snapshot) else { return WindowsThisSecond::default() };
        WindowsThisSecond {
            on_screen_front_to_back: snapshot.windows.clone(),
            apps_of_off_screen_windows_hidden_from_capture: snapshot
                .apps_of_off_screen_windows_hidden_from_capture
                .clone(),
        }
    }
}

impl ProcessSource for ReplayMachine {
    fn reset(&mut self) {}

    fn cpu_by_app(&mut self) -> BTreeMap<String, f64> {
        self.state.borrow().frame().map(|frame| frame.snapshot.cpu_by_app.clone()).unwrap_or_default()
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
        let state = self.state.borrow();
        let Some(snapshot) = state.frame().map(|frame| &frame.snapshot) else { return Focus::default() };
        Focus { app: snapshot.focused_app.clone(), seconds_since_the_last_input: snapshot.seconds_since_the_last_input }
    }
}

impl NetworkFeed for ReplayMachine {
    fn is_network_visible(&mut self) -> bool {
        self.state.borrow().frame().is_none_or(|frame| frame.snapshot.is_network_visible)
    }

    fn drain(&mut self) -> Connections {
        let mut state = self.state.borrow_mut();
        if state.has_drained_this_second {
            return Connections::default();
        }
        state.has_drained_this_second = true;
        state
            .frame()
            .map(|frame| Connections {
                by_app: frame.snapshot.connections.clone(),
                of_programs_that_could_not_be_named: frame.snapshot.connections_of_programs_that_could_not_be_named,
            })
            .unwrap_or_default()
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
