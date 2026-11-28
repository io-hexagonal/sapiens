// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{EnvironmentFacts, EnvironmentSource};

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
