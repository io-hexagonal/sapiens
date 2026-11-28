// SPDX-License-Identifier: AGPL-3.0-only

//! The process the user is really interacting with.
//!
//! Where to start: the foreground window and the process that owns it. A panel or overlay
//! can take keys without becoming the foreground window, so check which window holds
//! keyboard focus as well, and report the process that actually receives the input.
//! Report `None` while the user is idle.

use sapiens_ports::driven::{FocusSource, Pid};

/// Reads keyboard focus on Windows. Not written yet: reports that nobody has it.
#[derive(Debug, Default)]
pub struct WindowsFocusSource;

impl WindowsFocusSource {
    pub fn new() -> Self {
        Self
    }
}

impl FocusSource for WindowsFocusSource {
    fn focused_pid(&mut self) -> Option<Pid> {
        None
    }
}
