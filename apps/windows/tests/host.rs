// SPDX-License-Identifier: AGPL-3.0-only

//! The host, as far as it can be tested before the adapters read anything.

#[test]
fn a_host_that_cannot_see_yet_says_so_instead_of_reporting_a_clean_machine() {
    let mut poller = sapiens_windows::poller();
    poller.start();
    let report = poller.tick();
    assert_eq!(report.apps.len(), 0);
    assert_eq!(report.wants_origin, Vec::<String>::new());
    assert_eq!(report.notes.len(), 2, "{:?}", report.notes);
    assert!(report.notes[0].contains("connections cannot be observed"));
    assert!(report.notes[1].contains("keyboard focus"));
}
