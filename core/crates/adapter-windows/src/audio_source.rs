// SPDX-License-Identifier: AGPL-3.0-only

//! Which apps are capturing from a microphone, and which are playing audio.
//!
//! Where to start: the audio sessions of the capture and render devices, each of which
//! names the process that owns it and says whether it is active. On/off status only: this
//! adapter must never open a device or touch the audio itself.

use sapiens_ports::driven::{AudioActivity, AudioSource};

/// Reads audio activity on Windows. Not written yet: reports silence.
#[derive(Debug, Default)]
pub struct WindowsAudioSource;

impl WindowsAudioSource {
    pub fn new() -> Self {
        Self
    }
}

impl AudioSource for WindowsAudioSource {
    fn activity(&mut self) -> AudioActivity {
        AudioActivity::default()
    }
}
