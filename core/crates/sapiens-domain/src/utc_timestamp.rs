// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::civil_date::CivilDate;

const DATE_AND_TIME_PATTERN: &[u8] = b"0000-00-00T00:00:00";
const MOST_FRACTION_DIGITS: usize = 9;
const LAST_HOUR_OF_A_DAY: u32 = 23;
const LAST_MINUTE_OF_AN_HOUR: u32 = 59;
const LAST_SECOND_OF_A_MINUTE: u32 = 59;
const SECONDS_IN_A_MINUTE: u64 = 60;
const SECONDS_IN_AN_HOUR: u64 = 3_600;
const SECONDS_IN_A_DAY: u64 = 86_400;
const LAST_SECOND_OF_THE_YEAR_9999_SINCE_1970: u64 = 253_402_300_799;
const STARTS_THE_TIME_OF_DAY: char = 'T';

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UtcTimestamp(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAUtcTimestamp(String);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimestampParts {
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl fmt::Display for NotAUtcTimestamp {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?} is not a time in UTC such as 2026-12-04T10:00:00Z", self.0)
    }
}

impl UtcTimestamp {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn at_seconds_since_1970(seconds_since_1970: u64) -> Self {
        let seconds = seconds_since_1970.min(LAST_SECOND_OF_THE_YEAR_9999_SINCE_1970);
        let CivilDate { year, month, day } = CivilDate::of_days_since_1970(seconds / SECONDS_IN_A_DAY);
        let second_of_the_day = seconds % SECONDS_IN_A_DAY;
        let (hour, minute, second) = (
            second_of_the_day / SECONDS_IN_AN_HOUR,
            second_of_the_day % SECONDS_IN_AN_HOUR / SECONDS_IN_A_MINUTE,
            second_of_the_day % SECONDS_IN_A_MINUTE,
        );
        UtcTimestamp(format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"))
    }

    pub fn date(&self) -> &str {
        self.0.split_once(STARTS_THE_TIME_OF_DAY).map_or(&self.0, |(date, _)| date)
    }

    pub fn parts(&self) -> TimestampParts {
        let without_zone = self.0.strip_suffix('Z').unwrap_or(&self.0);
        let date_and_time = without_zone.split_once('.').map_or(without_zone, |(date_and_time, _)| date_and_time);
        parts_of(date_and_time.as_bytes())
    }
}

impl TryFrom<String> for UtcTimestamp {
    type Error = NotAUtcTimestamp;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if is_utc_timestamp(&text) {
            Ok(UtcTimestamp(text))
        } else {
            Err(NotAUtcTimestamp(text))
        }
    }
}

impl TryFrom<&str> for UtcTimestamp {
    type Error = NotAUtcTimestamp;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        UtcTimestamp::try_from(text.to_string())
    }
}

impl From<UtcTimestamp> for String {
    fn from(timestamp: UtcTimestamp) -> String {
        timestamp.0
    }
}

fn is_utc_timestamp(text: &str) -> bool {
    let Some(without_zone) = text.strip_suffix('Z') else { return false };
    let (date_and_time, fraction) = match without_zone.split_once('.') {
        Some((date_and_time, fraction)) => (date_and_time, Some(fraction)),
        None => (without_zone, None),
    };
    fraction.is_none_or(is_fraction_of_a_second) && is_calendar_date_and_time(date_and_time.as_bytes())
}

fn is_fraction_of_a_second(digits: &str) -> bool {
    (1..=MOST_FRACTION_DIGITS).contains(&digits.len()) && digits.bytes().all(|digit| digit.is_ascii_digit())
}

fn is_calendar_date_and_time(text: &[u8]) -> bool {
    let has_the_shape = text.len() == DATE_AND_TIME_PATTERN.len()
        && text.iter().zip(DATE_AND_TIME_PATTERN).all(|(found, expected)| match expected {
            b'0' => found.is_ascii_digit(),
            separator => found == separator,
        });
    if !has_the_shape {
        return false;
    }
    let TimestampParts { year, month, day, hour, minute, second } = parts_of(text);
    (1..=days_in(month, year)).contains(&day)
        && hour <= LAST_HOUR_OF_A_DAY
        && minute <= LAST_MINUTE_OF_AN_HOUR
        && second <= LAST_SECOND_OF_A_MINUTE
}

fn parts_of(date_and_time: &[u8]) -> TimestampParts {
    let mut numbers = date_and_time.split(|byte| !byte.is_ascii_digit()).map(|digits| {
        digits.iter().fold(0_u32, |sum, digit| sum.saturating_mul(10).saturating_add(u32::from(digit - b'0')))
    });
    let mut next_number = || numbers.next().unwrap_or_default();
    TimestampParts {
        year: next_number(),
        month: next_number(),
        day: next_number(),
        hour: next_number(),
        minute: next_number(),
        second: next_number(),
    }
}

fn days_in(month: u32, year: u32) -> u32 {
    let is_leap_year = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_read(text: &str) -> bool {
        UtcTimestamp::try_from(text).is_ok()
    }

    fn at(seconds_since_1970: u64) -> String {
        let timestamp = UtcTimestamp::at_seconds_since_1970(seconds_since_1970);
        assert!(is_read(timestamp.as_str()), "{timestamp:?}");
        timestamp.0
    }

    #[test]
    fn a_count_of_seconds_since_1970_is_the_date_and_time_in_utc() {
        assert_eq!(at(0), "1970-01-01T00:00:00Z");
        assert_eq!(at(1_796_378_400), "2026-12-04T10:00:00Z");
        assert_eq!(at(1_796_378_400 + 45 * 60 + 7), "2026-12-04T10:45:07Z");
    }

    #[test]
    fn leap_days_and_the_ends_of_years_fall_where_the_calendar_puts_them() {
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(at(1_709_251_199), "2024-02-29T23:59:59Z");
        assert_eq!(at(1_709_251_200), "2024-03-01T00:00:00Z");
        assert_eq!(at(1_767_225_599), "2025-12-31T23:59:59Z");
        assert_eq!(at(4_102_444_800), "2100-01-01T00:00:00Z");
        assert_eq!(at(4_107_456_000), "2100-02-28T00:00:00Z");
        assert_eq!(at(4_107_542_400), "2100-03-01T00:00:00Z");
    }

    #[test]
    fn a_count_past_the_last_year_a_timestamp_can_write_is_held_to_its_last_second() {
        assert_eq!(at(253_402_300_799), "9999-12-31T23:59:59Z");
        assert_eq!(at(253_402_300_800), "9999-12-31T23:59:59Z");
        assert_eq!(at(u64::MAX), "9999-12-31T23:59:59Z");
    }

    #[test]
    fn the_date_of_a_timestamp_is_its_first_ten_characters() {
        assert_eq!(UtcTimestamp::try_from("2026-12-04T10:02:11.5Z").unwrap().date(), "2026-12-04");
    }

    #[test]
    fn the_parts_of_a_timestamp_are_its_numbers_with_any_fraction_of_a_second_left_out() {
        let parts = UtcTimestamp::try_from("2026-02-04T09:07:05.25Z").unwrap().parts();
        assert_eq!(parts, TimestampParts { year: 2026, month: 2, day: 4, hour: 9, minute: 7, second: 5 });
        let written = UtcTimestamp::at_seconds_since_1970(1_798_761_599).parts();
        assert_eq!(written, TimestampParts { year: 2026, month: 12, day: 31, hour: 23, minute: 59, second: 59 });
    }

    #[test]
    fn a_time_in_utc_with_a_z_is_read_and_kept_as_written() {
        let timestamp = UtcTimestamp::try_from("2026-12-04T10:00:00Z").unwrap();
        assert_eq!(timestamp.as_str(), "2026-12-04T10:00:00Z");
        assert_eq!(serde_json::to_string(&timestamp).unwrap(), "\"2026-12-04T10:00:00Z\"");
        assert_eq!(serde_json::from_str::<UtcTimestamp>("\"2026-12-04T10:00:00Z\"").unwrap(), timestamp);
    }

    #[test]
    fn a_fraction_of_a_second_is_read_up_to_nine_digits() {
        assert!(is_read("2026-12-04T10:00:00.5Z"));
        assert!(is_read("2026-12-04T10:00:00.000Z"));
        assert!(is_read("2026-12-04T10:00:00.123456789Z"));
        assert!(!is_read("2026-12-04T10:00:00.1234567890Z"));
        assert!(!is_read("2026-12-04T10:00:00.Z"));
        assert!(!is_read("2026-12-04T10:00:00.5aZ"));
    }

    #[test]
    fn a_time_without_a_z_or_in_another_zone_is_refused() {
        assert!(!is_read("2026-12-04T10:00:00"));
        assert!(!is_read("2026-12-04T10:00:00+01:00"));
        assert!(!is_read("2026-12-04T10:00:00z"));
        assert!(!is_read("2026-12-04 10:00:00Z"));
        assert!(!is_read("2026-12-04T10:00Z"));
        assert!(!is_read("04/12/2026"));
        assert!(!is_read(""));
        assert!(serde_json::from_str::<UtcTimestamp>("1796378400").is_err());
    }

    #[test]
    fn each_part_is_held_to_its_range_at_the_boundary() {
        assert!(is_read("2026-01-01T00:00:00Z"));
        assert!(is_read("2026-12-31T23:59:59Z"));
        assert!(!is_read("2026-00-10T10:00:00Z"));
        assert!(!is_read("2026-13-10T10:00:00Z"));
        assert!(!is_read("2026-12-00T10:00:00Z"));
        assert!(!is_read("2026-12-32T10:00:00Z"));
        assert!(!is_read("2026-12-04T24:00:00Z"));
        assert!(!is_read("2026-12-04T10:60:00Z"));
        assert!(!is_read("2026-12-04T10:00:60Z"));
    }

    #[test]
    fn a_day_exists_only_in_a_month_that_has_it() {
        assert!(is_read("2026-04-30T10:00:00Z"));
        assert!(!is_read("2026-04-31T10:00:00Z"));
        assert!(is_read("2028-02-29T10:00:00Z"));
        assert!(!is_read("2026-02-29T10:00:00Z"));
        assert!(is_read("2000-02-29T10:00:00Z"));
        assert!(!is_read("2100-02-29T10:00:00Z"));
    }

    #[test]
    fn the_refusal_names_what_was_sent() {
        let refusal = UtcTimestamp::try_from("tomorrow").unwrap_err().to_string();
        assert!(refusal.contains("\"tomorrow\""), "{refusal}");
    }
}
