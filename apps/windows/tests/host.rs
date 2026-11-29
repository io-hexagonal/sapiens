// SPDX-License-Identifier: AGPL-3.0-only
#![cfg(not(windows))]

#[test]
fn on_another_system_the_host_says_it_cannot_see_instead_of_reporting_a_clean_machine() {
    let mut poller = sapiens_windows::poller();
    poller.start_without_an_opening();
    let report = poller.tick();
    assert_eq!(report.apps.len(), 0);
    assert_eq!(report.origins_wanted, Vec::<String>::new());
    let not_covered: Vec<&str> = report.not_covered.iter().map(|spot| spot.what.as_str()).collect();
    assert_eq!(not_covered, ["Network connections", "Keyboard focus", "Windows hidden from screen sharing"]);
}
