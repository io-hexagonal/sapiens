// SPDX-License-Identifier: AGPL-3.0-only
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SecondsNotObserved {
    first_second_observed_at: Option<Duration>,
    how_much_earlier_the_schedule_began: Duration,
    seconds_accounted_for: u64,
}

impl SecondsNotObserved {
    pub(crate) fn before_a_second_observed_at(&mut self, time_it_has_run: Duration) -> u32 {
        let Some(first_second_observed_at) = self.first_second_observed_at else {
            self.first_second_observed_at = Some(time_it_has_run);
            self.seconds_accounted_for = 1;
            return 0;
        };
        let time_since_the_first = time_it_has_run.saturating_sub(first_second_observed_at);
        let on_the_schedule = time_since_the_first.saturating_add(self.how_much_earlier_the_schedule_began);
        let whole_seconds_on_the_schedule = on_the_schedule.as_secs();
        if whole_seconds_on_the_schedule < self.seconds_accounted_for {
            self.how_much_earlier_the_schedule_began =
                Duration::from_secs(self.seconds_accounted_for).saturating_sub(time_since_the_first);
        }
        let not_observed = whole_seconds_on_the_schedule.saturating_sub(self.seconds_accounted_for);
        let stated = u32::try_from(not_observed).unwrap_or(u32::MAX);
        self.seconds_accounted_for = self.seconds_accounted_for.saturating_add(u64::from(stated)).saturating_add(1);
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

    fn stated_before_seconds_observed_at(milliseconds_on_the_clock: &[u64]) -> Vec<u32> {
        let mut not_observed = SecondsNotObserved::default();
        milliseconds_on_the_clock
            .iter()
            .map(|milliseconds| not_observed.before_a_second_observed_at(Duration::from_millis(*milliseconds)))
            .collect()
    }

    #[test]
    fn seconds_observed_one_after_the_other_leave_none_between_them_however_the_ticks_drift() {
        assert_eq!(stated_before_seconds_observed_at(&[100_000, 101_000, 101_900, 103_100, 104_490]), [0; 5]);
    }

    #[test]
    fn a_tick_half_a_second_late_or_more_followed_by_one_on_time_states_nothing() {
        assert_eq!(stated_before_seconds_observed_at(&[100_000, 101_500, 102_000, 103_900, 104_000]), [0; 5]);
    }

    #[test]
    fn the_seconds_no_tick_came_in_are_stated_once_before_the_second_that_follows_them() {
        assert_eq!(stated_before_seconds_observed_at(&[100_000, 102_000, 103_000]), [0, 1, 0]);
        assert_eq!(stated_before_seconds_observed_at(&[100_000, 166_000, 167_000]), [0, 65, 0], "the computer slept");
    }

    #[test]
    fn a_first_tick_that_came_late_does_not_hide_a_second_missed_later() {
        assert_eq!(stated_before_seconds_observed_at(&[1_900, 2_001, 3_001, 5_001, 6_001]), [0, 0, 0, 1, 0]);
    }

    #[test]
    fn a_reading_that_takes_more_than_two_seconds_states_the_two_it_took_the_place_of() {
        assert_eq!(stated_before_seconds_observed_at(&[1_000, 4_000, 7_000]), [0, 2, 2]);
    }

    #[test]
    fn ticks_closer_than_a_second_state_nothing_and_do_not_hide_a_later_gap() {
        assert_eq!(stated_before_seconds_observed_at(&[10_000, 10_300, 10_600, 11_000, 14_000]), [0, 0, 0, 0, 2]);
    }

    #[test]
    fn a_second_that_was_not_shown_is_stated_with_the_gap_before_it_before_the_next_second_shown() {
        let mut not_observed = SecondsNotObserved::default();
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(10)), 0);
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(13)), 2);
        not_observed.the_second_was_not_shown(2);
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(14)), 3);
    }

    #[test]
    fn a_first_second_that_was_not_shown_is_stated_before_the_next() {
        let mut not_observed = SecondsNotObserved::default();
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(10)), 0);
        not_observed.the_second_was_not_shown(0);
        assert_eq!(not_observed.before_a_second_observed_at(Duration::from_secs(11)), 1);
    }

    #[test]
    fn a_gap_longer_than_the_count_can_hold_is_the_largest_count() {
        let mut not_observed = SecondsNotObserved::default();
        not_observed.before_a_second_observed_at(Duration::ZERO);
        assert_eq!(not_observed.before_a_second_observed_at(Duration::MAX), u32::MAX);
    }
}
