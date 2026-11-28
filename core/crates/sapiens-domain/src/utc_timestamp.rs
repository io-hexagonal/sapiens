// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

const DATE_AND_TIME_PATTERN: &[u8] = b"0000-00-00T00:00:00";
const MOST_FRACTION_DIGITS: usize = 9;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct UtcTimestamp(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotAUtcTimestamp(String);

impl fmt::Display for NotAUtcTimestamp {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?} is not a time in UTC such as 2026-12-04T10:00:00Z", self.0)
    }
}

impl UtcTimestamp {
    pub fn as_str(&self) -> &str {
        &self.0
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
    let number =
        |from: usize, to: usize| text[from..to].iter().fold(0, |sum, digit| sum * 10 + u32::from(digit - b'0'));
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    let (hour, minute, second) = (number(11, 13), number(14, 16), number(17, 19));
    (1..=days_in(month, year)).contains(&day) && hour <= 23 && minute <= 59 && second <= 59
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
