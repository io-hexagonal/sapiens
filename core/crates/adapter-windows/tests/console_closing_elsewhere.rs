// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
#![cfg(not(windows))]
use adapter_windows::ConsoleClosing;

#[test]
fn on_another_system_the_console_is_never_asked_to_close_or_interrupted() {
    let closing = ConsoleClosing::watch();
    assert!(!closing.was_asked());
    assert!(!closing.was_interrupted_since_it_was_last_asked());
    closing.let_it_close();
    assert!(!closing.was_asked());
}
