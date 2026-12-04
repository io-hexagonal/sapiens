// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::Usage;

use super::history::History;
use super::sample::{Sample, LEAST_PERCENT_OF_ONE_CORE_TO_BE_BUSY};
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

pub(super) fn history_of(samples: Vec<Sample>) -> History {
    let mut history = History::default();
    for (second, sample) in samples.into_iter().enumerate() {
        history.push(sample, second as u64);
    }
    history
}

pub(super) fn windowed() -> Sample {
    Sample { usable_windows: 1, ..Sample::default() }
}

pub(super) fn busy() -> Sample {
    Sample { cpu: LEAST_PERCENT_OF_ONE_CORE_TO_BE_BUSY, ..Sample::default() }
}
