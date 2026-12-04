// SPDX-License-Identifier: AGPL-3.0-only
#![allow(dead_code, reason = "each test file uses the part of this it needs")]
use std::time::Duration;

use sapiens_domain::Invitation;
use sapiens_windows::session::Clock;

pub const INVITATION: &str = include_str!("../../../../core/fixtures/formats/invitation.json");
pub const TEN_O_CLOCK_ON_THE_DAY: u64 = 1_796_378_400;

pub struct ClockWhoseEveryReadingOfTheMachineTakes {
    pub has_run: Duration,
    pub a_reading_takes: Duration,
}

impl ClockWhoseEveryReadingOfTheMachineTakes {
    pub fn no_time() -> Self {
        Self::taking(Duration::ZERO)
    }

    pub fn taking(a_reading_takes: Duration) -> Self {
        ClockWhoseEveryReadingOfTheMachineTakes { has_run: Duration::ZERO, a_reading_takes }
    }
}

impl Clock for ClockWhoseEveryReadingOfTheMachineTakes {
    fn seconds_since_1970(&self) -> u64 {
        TEN_O_CLOCK_ON_THE_DAY + self.has_run.as_secs()
    }

    fn time_it_has_run(&self) -> Duration {
        self.has_run
    }

    fn wait(&mut self, how_long: Duration) {
        self.has_run += how_long + self.a_reading_takes;
    }
}

pub fn invitation() -> Invitation {
    serde_json::from_str(INVITATION).unwrap()
}

pub fn fields_of_the_invitation_with(field: &str, value: serde_json::Value) -> serde_json::Value {
    let mut fields: serde_json::Value = serde_json::from_str(INVITATION).unwrap();
    fields[field] = value;
    fields
}

pub fn invitation_with(field: &str, value: serde_json::Value) -> Invitation {
    serde_json::from_value(fields_of_the_invitation_with(field, value)).unwrap()
}

pub fn invitation_of(minutes: u32) -> Invitation {
    invitation_with("minutes", serde_json::json!(minutes))
}
