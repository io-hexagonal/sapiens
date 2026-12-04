// SPDX-License-Identifier: AGPL-3.0-only
const SECONDS_IN_A_MINUTE: u32 = 60;
const SECONDS_IN_AN_HOUR: u32 = 60 * SECONDS_IN_A_MINUTE;

pub fn duration_in_words(seconds: u32) -> String {
    let hours = seconds / SECONDS_IN_AN_HOUR;
    let minutes = seconds % SECONDS_IN_AN_HOUR / SECONDS_IN_A_MINUTE;
    let rest = seconds % SECONDS_IN_A_MINUTE;
    if hours > 0 {
        format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m {rest:02}s")
    } else {
        format!("{rest}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_duration_is_written_as_the_wording_shared_with_the_site_and_the_app_says() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/wording/durations.json")).unwrap();
        let durations = fixture["durations"].as_array().unwrap();
        assert!(durations.len() > 5, "the durations are missing");
        for duration in durations {
            let seconds = u32::try_from(duration["seconds"].as_u64().unwrap()).unwrap();
            assert_eq!(duration_in_words(seconds), duration["inWords"].as_str().unwrap(), "{seconds} seconds");
        }
    }
}
