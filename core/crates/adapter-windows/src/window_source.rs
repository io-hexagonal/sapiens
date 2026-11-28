// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{ObservedWindow, WindowSource};

#[derive(Debug, Default)]
pub struct WindowsWindowSource;

impl WindowsWindowSource {
    pub fn new() -> Self {
        Self
    }
}

impl WindowSource for WindowsWindowSource {
    fn on_screen(&mut self) -> Vec<ObservedWindow> {
        Vec::new()
    }

    fn hidden_from_capture_off_screen(&mut self) -> Vec<ObservedWindow> {
        Vec::new()
    }
}
