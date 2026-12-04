// SPDX-License-Identifier: AGPL-3.0-only
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SecondsNotObserved {
    observing_began_at: Option<Duration>,
    how_much_earlier_the_schedule_began: Duration,
    seconds_accounted_for: u64,
}

impl SecondsNotObserved {
    pub(crate) fn since_observing_began_at(time_it_has_run: Duration) -> Self {
        SecondsNotObserved { observing_began_at: Some(time_it_has_run), ..Self::default() }
    }

    pub(crate) fn before_a_second_observed_at(&mut self, time_it_has_run: Duration) -> u32 {
        let observing_began_at = *self.observing_began_at.get_or_insert(time_it_has_run);
        let this_second = self.seconds_accounted_for.saturating_add(1);
        let since_observing_began = time_it_has_run.saturating_sub(observing_began_at);
        let mut whole_seconds_on_the_schedule =
            since_observing_began.saturating_add(self.how_much_earlier_the_schedule_began).as_secs();
        if whole_seconds_on_the_schedule < this_second {
            self.how_much_earlier_the_schedule_began =
                Duration::from_secs(this_second).saturating_sub(since_observing_began);
            whole_seconds_on_the_schedule = this_second;
        }
        let stated = u32::try_from(whole_seconds_on_the_schedule - this_second).unwrap_or(u32::MAX);
        self.seconds_accounted_for = this_second.saturating_add(u64::from(stated));
        stated
    }

    pub(crate) fn the_second_was_not_shown(&mut self, seconds_not_observed_before_it: u32) {
        self.seconds_accounted_for =
            self.seconds_accounted_for.saturating_sub(u64::from(seconds_not_observed_before_it).saturating_add(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHARED_CASES: &str = include_str!("../../../fixtures/formats/seconds-not-observed.json");

    #[test]
    fn every_shared_case_states_what_it_says() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(SHARED_CASES).unwrap();
        for case in cases {
            let milliseconds = |value: &serde_json::Value| Duration::from_millis(value.as_u64().unwrap());
            let not_shown: Vec<usize> =
                case["ticksNotShown"].as_array().unwrap().iter().map(|tick| tick.as_u64().unwrap() as usize).collect();
            let mut not_observed =
                SecondsNotObserved::since_observing_began_at(milliseconds(&case["beganAtMilliseconds"]));
            let mut stated = Vec::new();
            for (tick, at) in case["ticksAtMilliseconds"].as_array().unwrap().iter().enumerate() {
                let before_it = not_observed.before_a_second_observed_at(milliseconds(at));
                if not_shown.contains(&tick) {
                    not_observed.the_second_was_not_shown(before_it);
                }
                stated.push(serde_json::json!(before_it));
            }
            assert_eq!(&serde_json::Value::from(stated), &case["stated"], "{}", case["case"]);
        }
    }

    #[test]
    fn a_poller_never_begun_takes_its_first_tick_for_its_first_second() {
        let mut not_observed = SecondsNotObserved::default();
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(100)), 0);
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(101)), 0);
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(103)), 1);
    }

    #[test]
    fn a_gap_longer_than_the_count_can_hold_is_the_largest_count() {
        let mut not_observed = SecondsNotObserved::since_observing_began_at(Duration::ZERO);
        not_observed.before_a_second_observed_at(Duration::from_secs(1));
        assert_eq!(not_observed.before_a_second_observed_at(Duration::MAX), u32::MAX);
    }
}
