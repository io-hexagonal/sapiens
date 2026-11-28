// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{InputSource, InputTotals};

#[derive(Debug, Default)]
pub struct WindowsInputSource;

impl WindowsInputSource {
    pub fn new() -> Self {
        Self
    }
}

impl InputSource for WindowsInputSource {
    fn totals(&mut self) -> InputTotals {
        InputTotals::default()
    }
}
