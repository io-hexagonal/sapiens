// SPDX-License-Identifier: AGPL-3.0-only
use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_IN_A_MINUTE: u64 = 60;
const SECONDS_IN_AN_HOUR: u64 = 3_600;
const SECONDS_IN_A_DAY: u64 = 86_400;
const DAYS_FROM_YEAR_ZERO_TO_1970: u64 = 719_468;
const DAYS_IN_FOUR_HUNDRED_YEARS: u64 = 146_097;
const DAYS_IN_A_HUNDRED_YEARS: u64 = 36_524;
const DAYS_IN_FOUR_YEARS: u64 = 1_460;
const DAYS_IN_A_YEAR: u64 = 365;
const DAYS_FROM_MARCH_TO_THE_END_OF_FEBRUARY: u64 = 153;
const MONTHS_COUNTED_FROM_MARCH_BEFORE_JANUARY: u64 = 10;

pub fn seconds_since_1970_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

pub fn timestamp(seconds_since_1970: u64) -> String {
    let (year, month, day) = date_of(seconds_since_1970 / SECONDS_IN_A_DAY);
    let second_of_the_day = seconds_since_1970 % SECONDS_IN_A_DAY;
    let (hour, minute, second) = (
        second_of_the_day / SECONDS_IN_AN_HOUR,
        second_of_the_day % SECONDS_IN_AN_HOUR / SECONDS_IN_A_MINUTE,
        second_of_the_day % SECONDS_IN_A_MINUTE,
    );
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub fn time_of_day(seconds_since_1970: u64) -> String {
    let second_of_the_day = seconds_since_1970 % SECONDS_IN_A_DAY;
    format!(
        "{:02}:{:02} UTC",
        second_of_the_day / SECONDS_IN_AN_HOUR,
        second_of_the_day % SECONDS_IN_AN_HOUR / SECONDS_IN_A_MINUTE
    )
}

fn date_of(days_since_1970: u64) -> (u64, u64, u64) {
    let days = days_since_1970 + DAYS_FROM_YEAR_ZERO_TO_1970;
    let era = days / DAYS_IN_FOUR_HUNDRED_YEARS;
    let day_of_the_era = days % DAYS_IN_FOUR_HUNDRED_YEARS;
    let year_of_the_era = (day_of_the_era - day_of_the_era / DAYS_IN_FOUR_YEARS
        + day_of_the_era / DAYS_IN_A_HUNDRED_YEARS
        - day_of_the_era / (DAYS_IN_FOUR_HUNDRED_YEARS - 1))
        / DAYS_IN_A_YEAR;
    let day_of_the_year =
        day_of_the_era - (DAYS_IN_A_YEAR * year_of_the_era + year_of_the_era / 4 - year_of_the_era / 100);
    let month_counted_from_march = (5 * day_of_the_year + 2) / DAYS_FROM_MARCH_TO_THE_END_OF_FEBRUARY;
    let day = day_of_the_year - (DAYS_FROM_MARCH_TO_THE_END_OF_FEBRUARY * month_counted_from_march + 2) / 5 + 1;
    let is_january_or_february = month_counted_from_march >= MONTHS_COUNTED_FROM_MARCH_BEFORE_JANUARY;
    let month = if is_january_or_february { month_counted_from_march - 9 } else { month_counted_from_march + 3 };
    let year = year_of_the_era + era * 400 + u64::from(is_january_or_february);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_of_seconds_is_written_as_the_date_and_time_in_utc() {
        assert_eq!(timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp(1_796_378_400), "2026-12-04T10:00:00Z");
        assert_eq!(timestamp(1_796_378_400 + 45 * 60 + 7), "2026-12-04T10:45:07Z");
    }

    #[test]
    fn leap_days_and_the_ends_of_years_fall_where_the_calendar_puts_them() {
        assert_eq!(timestamp(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(timestamp(1_709_251_199), "2024-02-29T23:59:59Z");
        assert_eq!(timestamp(1_709_251_200), "2024-03-01T00:00:00Z");
        assert_eq!(timestamp(1_767_225_599), "2025-12-31T23:59:59Z");
        assert_eq!(timestamp(4_102_444_800), "2100-01-01T00:00:00Z");
        assert_eq!(timestamp(4_107_456_000), "2100-02-28T00:00:00Z");
        assert_eq!(timestamp(4_107_542_400), "2100-03-01T00:00:00Z");
    }

    #[test]
    fn the_time_of_day_is_said_in_hours_and_minutes() {
        assert_eq!(time_of_day(1_796_378_400 + 45 * 60 + 7), "10:45 UTC");
    }
}
