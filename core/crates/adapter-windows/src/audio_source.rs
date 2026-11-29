// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::{AudioActivity, AudioSource};

use crate::machine::audio;

#[derive(Debug, Default)]
pub struct WindowsAudioSource;

impl WindowsAudioSource {
    pub fn new() -> Self {
        Self
    }
}

impl AudioSource for WindowsAudioSource {
    fn activity(&mut self) -> AudioActivity {
        audio::activity()
    }
}
