// SPDX-License-Identifier: AGPL-3.0-only

//! How much the user typed, clicked and scrolled. Counts only, never which keys.
//!
//! Where to start: Windows keeps no running totals of input events to read, so this adapter
//! has to count them itself as they happen. Whatever mechanism is chosen, it must count and
//! nothing else: no key codes, no text, no pointer positions leave the adapter. Report the
//! totals since the adapter was created; the poller works out what was added each second.

use sapiens_ports::driven::{InputCounters, InputSource};

/// Counts input events on Windows. Not written yet: the totals stay at zero.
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
