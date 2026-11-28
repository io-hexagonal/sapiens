// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{InputCounters, InputSource};

#[derive(Debug, Default)]
pub struct WindowsInputSource;

impl WindowsInputSource {
    pub fn new() -> Self {
        Self
    }
}

impl InputSource for WindowsInputSource {
    fn counters(&mut self) -> InputCounters {
        InputCounters::default()
    }
}
