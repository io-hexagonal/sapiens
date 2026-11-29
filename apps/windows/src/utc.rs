// SPDX-License-Identifier: AGPL-3.0-only
use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_IN_A_MINUTE: u64 = 60;
const SECONDS_IN_AN_HOUR: u64 = 3_600;
const SECONDS_IN_A_DAY: u64 = 86_400;
const DAYS_FROM_1_MARCH_OF_YEAR_ZERO_TO_1970: u64 = 719_468;
const YEARS_IN_AN_ERA: u64 = 400;
const YEARS_IN_A_CENTURY: u64 = 100;
const YEARS_FROM_ONE_LEAP_DAY_TO_THE_NEXT: u64 = 4;
const DAYS_IN_AN_ERA: u64 = 146_097;
const LAST_DAY_OF_AN_ERA: u64 = DAYS_IN_AN_ERA - 1;
const DAYS_IN_A_CENTURY_WITHOUT_ITS_LAST_LEAP_DAY: u64 = 36_524;
const DAYS_IN_FOUR_YEARS_WITHOUT_A_LEAP_DAY: u64 = 1_460;
const DAYS_IN_A_YEAR_WITHOUT_A_LEAP_DAY: u64 = 365;
const MONTHS_IN_A_YEAR: u64 = 12;
const NUMBER_OF_MARCH_AMONG_THE_MONTHS: u64 = 3;
const MONTHS_COUNTED_FROM_MARCH_BEFORE_JANUARY: u64 = 10;
const MONTHS_AFTER_WHICH_THEIR_LENGTHS_REPEAT: u64 = 5;
const DAYS_IN_THE_FIVE_MONTHS_FROM_MARCH: u64 = 153;
const ROUNDING_THAT_PUTS_EACH_MONTH_OF_31_DAYS_IN_ITS_PLACE: u64 = 2;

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
    let days = days_since_1970 + DAYS_FROM_1_MARCH_OF_YEAR_ZERO_TO_1970;
    let era = days / DAYS_IN_AN_ERA;
    let day_of_the_era = days % DAYS_IN_AN_ERA;
    let year_of_the_era = year_counted_from_march(day_of_the_era);
    let day_of_the_year = day_of_the_era - first_day_of_the_year_counted_from_march(year_of_the_era);
    let month_counted_from_march = month_counted_from_march(day_of_the_year);
    let day = day_of_the_year - first_day_of_the_month_counted_from_march(month_counted_from_march) + 1;
    let is_january_or_february = month_counted_from_march >= MONTHS_COUNTED_FROM_MARCH_BEFORE_JANUARY;
    let month = month_counted_from_march + NUMBER_OF_MARCH_AMONG_THE_MONTHS
        - if is_january_or_february { MONTHS_IN_A_YEAR } else { 0 };
    let year = year_of_the_era + era * YEARS_IN_AN_ERA + u64::from(is_january_or_february);
    (year, month, day)
}

fn year_counted_from_march(day_of_the_era: u64) -> u64 {
    let leap_days_before = day_of_the_era / DAYS_IN_FOUR_YEARS_WITHOUT_A_LEAP_DAY
        - day_of_the_era / DAYS_IN_A_CENTURY_WITHOUT_ITS_LAST_LEAP_DAY
        + day_of_the_era / LAST_DAY_OF_AN_ERA;
    (day_of_the_era - leap_days_before) / DAYS_IN_A_YEAR_WITHOUT_A_LEAP_DAY
}

fn first_day_of_the_year_counted_from_march(year_of_the_era: u64) -> u64 {
    let leap_days_before = year_of_the_era / YEARS_FROM_ONE_LEAP_DAY_TO_THE_NEXT - year_of_the_era / YEARS_IN_A_CENTURY;
    DAYS_IN_A_YEAR_WITHOUT_A_LEAP_DAY * year_of_the_era + leap_days_before
}

fn month_counted_from_march(day_of_the_year: u64) -> u64 {
    (MONTHS_AFTER_WHICH_THEIR_LENGTHS_REPEAT * day_of_the_year + ROUNDING_THAT_PUTS_EACH_MONTH_OF_31_DAYS_IN_ITS_PLACE)
        / DAYS_IN_THE_FIVE_MONTHS_FROM_MARCH
}

fn first_day_of_the_month_counted_from_march(month_counted_from_march: u64) -> u64 {
    (DAYS_IN_THE_FIVE_MONTHS_FROM_MARCH * month_counted_from_march
        + ROUNDING_THAT_PUTS_EACH_MONTH_OF_31_DAYS_IN_ITS_PLACE)
        / MONTHS_AFTER_WHICH_THEIR_LENGTHS_REPEAT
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
    fn every_day_of_five_centuries_is_the_day_after_the_one_before_it() {
        let (mut year, mut month, mut day) = (1970, 1, 1);
        for days_since_1970 in 0..500 * 366 {
            assert_eq!(date_of(days_since_1970), (year, month, day));
            let is_a_leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let days_in_the_month = match month {
                2 if is_a_leap_year => 29,
                2 => 28,
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            (year, month, day) = match (month, day) {
                (12, 31) => (year + 1, 1, 1),
                (_, last) if last == days_in_the_month => (year, month + 1, 1),
                _ => (year, month, day + 1),
            };
        }
    }

    #[test]
    fn the_time_of_day_is_said_in_hours_and_minutes() {
        assert_eq!(time_of_day(1_796_378_400 + 45 * 60 + 7), "10:45 UTC");
    }
}
