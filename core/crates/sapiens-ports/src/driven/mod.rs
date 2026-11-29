// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{Camera, ConnectionBurst, Environment, InputCounts, MicrophoneDevice, Origin};

pub type Pid = i64;

#[derive(Debug, Clone, PartialEq)]
pub struct ObservedWindow {
    pub pid: Pid,
    pub owner_name: String,
    pub width: f64,
    pub height: f64,
    pub alpha: f64,
    pub is_normal_level: bool,
    pub is_hidden_from_capture: bool,
}

pub trait WindowSource {
    fn on_screen(&mut self) -> Vec<ObservedWindow>;
    fn off_screen_hidden_from_capture(&mut self) -> Vec<ObservedWindow>;
}

pub trait ProcessSource {
    fn reset(&mut self);
    fn cpu_by_app(&mut self) -> BTreeMap<String, f64>;
    fn app_of(&mut self, pid: Pid) -> Option<String>;
    fn origin_of(&mut self, app: &str) -> Origin;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputTotals {
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
}

impl InputTotals {
    pub fn since(&self, earlier: &InputTotals) -> InputCounts {
        InputCounts {
            keys: self.keys.saturating_sub(earlier.keys),
            clicks: self.clicks.saturating_sub(earlier.clicks),
            scrolls: self.scrolls.saturating_sub(earlier.scrolls),
        }
    }
}

pub trait InputSource {
    fn totals(&mut self) -> InputTotals;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioActivity {
    pub using_microphone: Vec<String>,
    pub microphone_devices: Vec<MicrophoneDevice>,
    pub playing: Vec<String>,
}

pub trait AudioSource {
    fn activity(&mut self) -> AudioActivity;
}

pub trait CameraSource {
    fn cameras(&mut self) -> Vec<Camera>;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Focus {
    pub pid: Option<Pid>,
    pub seconds_since_the_last_input: u32,
}

pub trait FocusSource {
    fn focus(&mut self) -> Focus;
}

pub trait NetworkFeed {
    fn is_network_visible(&mut self) -> bool;
    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst>;
}

pub trait EnvironmentSource {
    fn facts(&mut self) -> Environment;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_give_what_was_added_and_nothing_when_a_total_went_backwards() {
        let earlier = InputTotals { keys: 100, clicks: 5, scrolls: 7 };
        let now = InputTotals { keys: 103, clicks: 9, scrolls: 2 };
        assert_eq!(now.since(&earlier), InputCounts { keys: 3, clicks: 4, scrolls: 0 });
    }
}
