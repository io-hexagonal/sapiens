// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{ConnectionBurst, InputCounts, Provenance};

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
    fn hidden_from_capture_off_screen(&mut self) -> Vec<ObservedWindow>;
}

pub trait ProcessSource {
    fn reset(&mut self);
    fn cpu_by_app(&mut self) -> BTreeMap<String, f64>;
    fn app_of(&mut self, pid: Pid) -> Option<String>;
    fn bundled_apps(&mut self) -> Vec<String>;
    fn provenance(&mut self, app: &str) -> Provenance;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputCounters {
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
}

impl InputCounters {
    pub fn since(&self, earlier: &InputCounters) -> InputCounts {
        InputCounts {
            keys: self.keys.saturating_sub(earlier.keys),
            clicks: self.clicks.saturating_sub(earlier.clicks),
            scrolls: self.scrolls.saturating_sub(earlier.scrolls),
        }
    }
}

pub trait InputSource {
    fn counters(&mut self) -> InputCounters;
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioActivity {
    pub recording: Vec<String>,
    pub playing: Vec<String>,
}

pub trait AudioSource {
    fn activity(&mut self) -> AudioActivity;
}

pub trait FocusSource {
    fn focused_pid(&mut self) -> Option<Pid>;
}

pub trait NetworkFeed {
    fn is_receiving(&mut self) -> bool;
    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentFacts {
    pub can_read_keyboard_focus: bool,
    pub display_count: u32,
    pub is_mirrored: bool,
    pub is_virtual_machine: bool,
}

impl Default for EnvironmentFacts {
    fn default() -> Self {
        EnvironmentFacts {
            can_read_keyboard_focus: true,
            display_count: 1,
            is_mirrored: false,
            is_virtual_machine: false,
        }
    }
}

pub trait EnvironmentSource {
    fn facts(&mut self) -> EnvironmentFacts;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_give_what_was_added_and_nothing_when_a_total_went_backwards() {
        let earlier = InputCounters { keys: 100, clicks: 5, scrolls: 7 };
        let now = InputCounters { keys: 103, clicks: 9, scrolls: 2 };
        assert_eq!(now.since(&earlier), InputCounts { keys: 3, clicks: 4, scrolls: 0 });
    }
}
