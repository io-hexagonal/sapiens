// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::Usage;

use super::sample::Sample;
use super::standing::Standing;

pub(super) fn idle() -> Standing {
    Standing {
        usage: Usage::Idle,
        reason: String::new(),
        flags: Vec::new(),
        surfaces: Vec::new(),
        is_user_facing: false,
    }
}

pub(super) fn hiding() -> Sample {
    Sample { on_screen_windows_hidden_from_capture: 1, ..Sample::default() }
}
