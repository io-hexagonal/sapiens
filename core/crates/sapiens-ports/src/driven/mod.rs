// SPDX-License-Identifier: AGPL-3.0-only

//! What the evidence rules need from the machine.
//!
//! All of these are asked once a second from one thread, so they should answer quickly.
//! The adapter decides what "the same app" means on its system (helper processes count as
//! their parent app) and must use one naming rule everywhere, so that windows, connections,
//! audio and processor evidence land on the same app.

use std::collections::BTreeMap;

use sapiens_domain::{ConnectionBurst, InputCounts, Provenance};

/// A process identifier, wide enough for any system.
pub type Pid = i64;

/// A window as the system reports it, before it is attributed to an app.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservedWindow {
    /// The process that owns the window.
    pub pid: Pid,
    /// The owner's name as the window system gives it: used when the process cannot be read.
    pub owner_name: String,
    pub width: f64,
    pub height: f64,
    /// 0 is fully transparent, 1 is solid.
    pub alpha: f64,
    /// An ordinary window, as opposed to one that floats above other apps (a panel, an overlay, "always on top").
    pub is_normal_level: bool,
    /// The window excludes itself from screenshots and screen sharing.
    pub is_hidden_from_capture: bool,
}

/// The windows the system knows about.
pub trait WindowSource {
    /// Windows on screen, front to back, without the system's own menu bar, dock or taskbar.
    fn on_screen(&mut self) -> Vec<ObservedWindow>;
    /// Windows that exclude themselves from capture and are not on screen right now
    /// (minimised, on another desktop, or not shown yet).
    fn hidden_from_capture_off_screen(&mut self) -> Vec<ObservedWindow>;
}

/// Running programs, grouped into apps.
pub trait ProcessSource {
    /// Called when a session begins.
    fn reset(&mut self);
    /// Processor use per app since the previous call, as a percentage of one core.
    fn cpu_by_app(&mut self) -> BTreeMap<String, f64>;
    /// The app a process belongs to, if it is one that can be read.
    fn app_of(&mut self, pid: Pid) -> Option<String>;
    /// Apps that are packaged as apps, as opposed to bare programs.
    fn bundled_apps(&mut self) -> Vec<String>;
    /// Who signed an app, where it runs from and what started it. May be slow the first
    /// time. Whatever cannot be read is left at its default, which means "not known".
    fn provenance(&mut self, app: &str) -> Provenance;
}

/// Running totals of input events for the whole system. Counts only, never which keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputCounters {
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
}

impl InputCounters {
    /// How many events happened since an earlier reading. A total that went backwards was
    /// restarted by the system, which counts as nothing new, not as billions of events.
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

/// Which apps are capturing from a microphone and which have audio output running.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioActivity {
    pub recording: Vec<String>,
    pub playing: Vec<String>,
}

/// On/off status only: the adapter must not open the devices.
pub trait AudioSource {
    fn activity(&mut self) -> AudioActivity;
}

/// The process the user is really interacting with, or `None` while idle.
pub trait FocusSource {
    fn focused_pid(&mut self) -> Option<Pid>;
}

/// New network connections, each with the app that opened it.
pub trait NetworkFeed {
    /// False when connections cannot be observed at all (the observer is not installed or not running).
    fn is_receiving(&mut self) -> bool;
    /// The connections opened since the previous call, by app.
    fn drain(&mut self) -> BTreeMap<String, ConnectionBurst>;
}

/// Facts about the machine that limit what the evidence can show.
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
