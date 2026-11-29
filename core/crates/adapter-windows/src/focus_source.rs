// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{Focus, FocusSource};

use crate::machine::focus;

#[derive(Debug, Default)]
pub struct WindowsFocusSource;

impl WindowsFocusSource {
    pub fn new() -> Self {
        Self
    }
}

impl FocusSource for WindowsFocusSource {
    fn focus(&mut self) -> Focus {
        focus::focus()
    }
}
