// SPDX-License-Identifier: AGPL-3.0-only

//! Facts about the machine that limit what the evidence can show.
//!
//! Where to start: the number of monitors and whether the desktop is duplicated onto
//! another one; whether the session is a remote desktop session; whether Windows itself is
//! running as a guest. `can_read_keyboard_focus` should be true once [`crate::focus_source`]
//! really reads focus, and false for as long as it cannot.

use sapiens_ports::driven::{EnvironmentFacts, EnvironmentSource};

/// Reads the environment on Windows. Not written yet: says that keyboard focus cannot be
/// read, which is true, and assumes nothing else.
#[derive(Debug, Default)]
pub struct WindowsEnvironmentSource;

impl WindowsEnvironmentSource {
    pub fn new() -> Self {
        Self
    }
}

impl EnvironmentSource for WindowsEnvironmentSource {
    fn facts(&mut self) -> EnvironmentFacts {
        EnvironmentFacts { can_read_keyboard_focus: false, ..EnvironmentFacts::default() }
    }
}
