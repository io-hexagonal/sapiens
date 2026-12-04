// SPDX-License-Identifier: AGPL-3.0-only
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::session::Clock;

#[derive(Debug, Clone, Copy)]
pub struct ClockOfThisComputer {
    was_started_at: Instant,
}

impl ClockOfThisComputer {
    pub fn started_now() -> Self {
        ClockOfThisComputer { was_started_at: Instant::now() }
    }
}

impl Clock for ClockOfThisComputer {
    fn seconds_since_1970(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
    }

    fn time_it_has_run(&self) -> Duration {
        self.was_started_at.elapsed()
    }

    fn wait(&mut self, how_long: Duration) {
        std::thread::sleep(how_long);
    }
}
