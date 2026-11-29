// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{FocusSource, Pid};

use crate::machine::focus;

#[derive(Debug, Default)]
pub struct WindowsFocusSource;

impl WindowsFocusSource {
    pub fn new() -> Self {
        Self
    }
}

impl FocusSource for WindowsFocusSource {
    fn focused_pid(&mut self) -> Option<Pid> {
        focus::focused_pid()
    }
}
