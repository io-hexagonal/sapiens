// SPDX-License-Identifier: AGPL-3.0-only

//! The windows on screen, and the ones that hide from capture.
//!
//! Where to start: enumerate top-level windows (`EnumWindows`), keep the ones that are
//! visible and not cloaked by the desktop window manager, and read for each:
//!
//! * the owning process (`GetWindowThreadProcessId`);
//! * its rectangle, and its opacity when it is a layered window;
//! * whether it is "always on top" (the `WS_EX_TOPMOST` extended style), which is this
//!   system's version of "not an ordinary window level";
//! * its display affinity (`GetWindowDisplayAffinity`): a window set to be excluded from
//!   capture is what `is_hidden_from_capture` means.
//!
//! The port wants windows front to back, without the taskbar and the shell's own surfaces.

use sapiens_ports::driven::{ObservedWindow, WindowSource};

/// Reads the windows of a Windows desktop. Not written yet: reports none.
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
