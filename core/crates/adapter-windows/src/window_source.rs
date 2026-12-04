// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{WindowSource, WindowsThisSecond};

use crate::machine::windows;

#[derive(Debug, Default)]
pub struct WindowsWindowSource;

impl WindowsWindowSource {
    pub fn new() -> Self {
        Self
    }
}

impl WindowSource for WindowsWindowSource {
    fn windows(&mut self) -> WindowsThisSecond {
        windows::this_second()
    }
}
