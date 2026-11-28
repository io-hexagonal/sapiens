// SPDX-License-Identifier: AGPL-3.0-only
/// "" for one, "s" for any other count.
pub(crate) fn plural(count: u32) -> &'static str {
    if count == 1 {
        ""
    } else {
        "s"
    }
}

/// "1h 05m", "12m 30s" or "8s".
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
        assert_eq!(plural(1), "");
        assert_eq!(plural(0), "s");
        assert_eq!(plural(2), "s");
    }

    #[test]
    fn formats_durations_at_each_scale() {
        assert_eq!(short_duration(0), "0s");
        assert_eq!(short_duration(8), "8s");
        assert_eq!(short_duration(750), "12m 30s");
        assert_eq!(short_duration(65), "1m 05s");
        assert_eq!(short_duration(3900), "1h 05m");
    }
}
