// SPDX-License-Identifier: AGPL-3.0-only
pub(crate) fn plural_suffix(count: u32) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

pub(crate) fn short_duration(seconds: u32) -> String {
    let (hours, minutes, rest) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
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
    fn only_one_is_singular() {
        assert_eq!(plural_suffix(1), "");
        assert_eq!(plural_suffix(0), "s");
        assert_eq!(plural_suffix(2), "s");
    }

    #[test]
    fn every_duration_is_written_as_the_wording_shared_with_the_site_and_the_app_says() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/wording/durations.json")).unwrap();
        let durations = fixture["durations"].as_array().unwrap();
        assert!(durations.len() > 5, "the durations are missing");
        for duration in durations {
            let seconds = u32::try_from(duration["seconds"].as_u64().unwrap()).unwrap();
            assert_eq!(short_duration(seconds), duration["inWords"].as_str().unwrap(), "{seconds} seconds");
        }
    }
}
