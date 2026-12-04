// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
#![cfg(not(windows))]
use sapiens_domain::{SessionOpening, UtcTimestamp};

#[test]
fn on_another_system_the_host_says_it_cannot_see_instead_of_reporting_a_clean_machine() {
    let mut poller = sapiens_windows::poller();
    let started_at = UtcTimestamp::try_from("2026-12-04T10:00:00Z").unwrap();
    poller.begin(SessionOpening::rehearsal(None, started_at));
    let report = poller.tick(std::time::Duration::ZERO);
    assert_eq!(report.apps.len(), 0);
    assert_eq!(report.origins_wanted, Vec::<String>::new());
    let not_covered: Vec<&str> = report.not_covered.iter().map(|spot| spot.what.as_str()).collect();
    assert_eq!(
        not_covered,
        [
            "Network connections",
            "Keyboard focus",
            "Typing, clicks and scrolling",
            "Windows hidden from screen sharing",
            "Which microphone each app used",
            "Cameras"
        ]
    );
}
