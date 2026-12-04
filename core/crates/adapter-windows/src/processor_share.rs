// SPDX-License-Identifier: AGPL-3.0-only
const PROCESSOR_TICKS_IN_A_SECOND: f64 = 10_000_000.0;
const PERCENT: f64 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProcessorTime {
    pub process_created_at: u64,
    pub ticks_used: u64,
}

pub(crate) fn percent_of_one_core(
    now: Option<ProcessorTime>,
    at_the_last_reading: Option<ProcessorTime>,
    seconds_since_the_last_reading: f64,
) -> f64 {
    let (Some(now), Some(earlier)) = (now, at_the_last_reading) else {
        return 0.0;
    };
    let is_the_same_process = now.process_created_at == earlier.process_created_at;
    if !is_the_same_process || seconds_since_the_last_reading <= 0.0 {
        return 0.0;
    }
    let ticks_used_since = now.ticks_used.saturating_sub(earlier.ticks_used) as f64;
    ticks_used_since / PROCESSOR_TICKS_IN_A_SECOND / seconds_since_the_last_reading * PERCENT
}

#[cfg(test)]
mod tests {
    use super::*;

    const CREATED_AT: u64 = 133_000_000_000_000_000;

    fn used(ticks_used: u64) -> ProcessorTime {
        ProcessorTime { process_created_at: CREATED_AT, ticks_used }
    }

    fn percent_between(now: ProcessorTime, earlier: ProcessorTime, seconds_between: f64) -> f64 {
        percent_of_one_core(Some(now), Some(earlier), seconds_between)
    }

    fn assert_percent(percent: f64, expected: f64) {
        assert!((percent - expected).abs() < 1e-9, "{percent} is not {expected}");
    }

    #[test]
    fn a_process_that_kept_one_core_busy_for_the_whole_second_is_at_one_hundred() {
        assert_percent(percent_between(used(10_000_000), used(0), 1.0), 100.0);
    }

    #[test]
    fn a_process_that_kept_two_cores_busy_is_at_two_hundred() {
        assert_percent(percent_between(used(25_000_000), used(5_000_000), 1.0), 200.0);
    }

    #[test]
    fn the_share_is_of_the_time_that_passed_between_the_two_readings() {
        assert_percent(percent_between(used(10_000_000), used(0), 2.0), 50.0);
        assert_percent(percent_between(used(2_500_000), used(0), 0.5), 50.0);
    }

    #[test]
    fn a_process_that_used_nothing_is_at_zero() {
        assert_percent(percent_between(used(7), used(7), 1.0), 0.0);
    }

    #[test]
    fn a_process_not_read_before_or_not_read_now_is_at_zero() {
        assert_percent(percent_of_one_core(Some(used(10_000_000)), None, 1.0), 0.0);
        assert_percent(percent_of_one_core(None, Some(used(0)), 1.0), 0.0);
        assert_percent(percent_of_one_core(None, None, 1.0), 0.0);
    }

    #[test]
    fn another_process_that_took_the_same_pid_is_not_charged_with_what_the_first_used() {
        let took_the_pid = ProcessorTime { process_created_at: CREATED_AT + 1, ticks_used: 10_000_000 };
        assert_percent(percent_between(took_the_pid, used(0), 1.0), 0.0);
    }

    #[test]
    fn no_time_between_the_readings_or_a_total_that_went_backwards_is_zero_and_never_a_division_by_nothing() {
        assert_percent(percent_between(used(10_000_000), used(0), 0.0), 0.0);
        assert_percent(percent_between(used(10_000_000), used(0), -1.0), 0.0);
        assert_percent(percent_between(used(1), used(10_000_000), 1.0), 0.0);
    }
}
