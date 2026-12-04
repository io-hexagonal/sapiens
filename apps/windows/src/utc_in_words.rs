// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::UtcTimestamp;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn hours_and_minutes(timestamp: &UtcTimestamp) -> String {
    let parts = timestamp.parts();
    format!("{:02}:{:02}", parts.hour, parts.minute)
}

pub fn time_of_day(timestamp: &UtcTimestamp) -> String {
    format!("{} UTC", hours_and_minutes(timestamp))
}

pub fn time_and_day(timestamp: &UtcTimestamp) -> String {
    let parts = timestamp.parts();
    let month = usize::try_from(parts.month).ok().and_then(|month| MONTHS.get(month.checked_sub(1)?));
    match month {
        Some(month) => format!("{} UTC on {} {month} {}", hours_and_minutes(timestamp), parts.day, parts.year),
        None => timestamp.as_str().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> UtcTimestamp {
        UtcTimestamp::try_from(text).unwrap()
    }

    #[test]
    fn the_time_of_day_is_said_in_hours_and_minutes_and_as_utc() {
        assert_eq!(time_of_day(&at("2026-12-04T10:45:07Z")), "10:45 UTC");
        assert_eq!(time_of_day(&at("2026-12-04T00:05:59.25Z")), "00:05 UTC");
    }

    #[test]
    fn a_time_and_its_day_are_said_with_the_month_by_name() {
        assert_eq!(time_and_day(&at("2026-12-04T10:00:00Z")), "10:00 UTC on 4 December 2026");
        assert_eq!(time_and_day(&at("2027-01-31T23:59:59.5Z")), "23:59 UTC on 31 January 2027");
    }
}
