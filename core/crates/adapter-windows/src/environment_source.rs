// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::Environment;
use sapiens_ports::driven::EnvironmentSource;

#[derive(Debug, Default)]
pub struct WindowsEnvironmentSource;

impl WindowsEnvironmentSource {
    pub fn new() -> Self {
        Self
    }
}

impl EnvironmentSource for WindowsEnvironmentSource {
    fn facts(&mut self) -> Environment {
        Environment {
            can_read_keyboard_focus: false,
            can_read_whether_windows_hide_from_capture: false,
            ..Environment::with_nothing_out_of_view()
        }
    }
}
