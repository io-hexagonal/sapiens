// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::Environment;
use sapiens_ports::driven::EnvironmentSource;

use crate::machine::environment;

#[derive(Debug, Default)]
pub struct WindowsEnvironmentSource;

impl WindowsEnvironmentSource {
    pub fn new() -> Self {
        Self
    }
}

impl EnvironmentSource for WindowsEnvironmentSource {
    fn facts(&mut self) -> Environment {
        environment::facts()
    }
}
