// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{InputSource, InputTotals};

use crate::machine::input;

#[derive(Debug)]
pub struct WindowsInputSource;

impl WindowsInputSource {
    pub fn new() -> Self {
        input::start_counting();
        WindowsInputSource
    }
}

impl Default for WindowsInputSource {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for WindowsInputSource {
    fn drop(&mut self) {
        input::stop_counting();
    }
}

impl InputSource for WindowsInputSource {
    fn totals(&mut self) -> InputTotals {
        input::totals()
    }
}
