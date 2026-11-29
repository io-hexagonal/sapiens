// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{ObservedWindow, WindowSource};

use crate::machine::windows;

#[derive(Debug, Default)]
pub struct WindowsWindowSource;

impl WindowsWindowSource {
    pub fn new() -> Self {
        Self
    }
}

impl WindowSource for WindowsWindowSource {
    fn on_screen(&mut self) -> Vec<ObservedWindow> {
        windows::on_screen()
    }

    fn off_screen_hidden_from_capture(&mut self) -> Vec<ObservedWindow> {
        windows::off_screen_hidden_from_capture()
    }
}
