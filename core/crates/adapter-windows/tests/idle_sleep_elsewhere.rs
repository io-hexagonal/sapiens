// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
#![cfg(not(windows))]
use adapter_windows::IdleSleepHeldOff;

#[test]
fn on_another_system_idle_sleep_is_held_off_and_let_go_without_reading_or_changing_anything() {
    let held = IdleSleepHeldOff::hold();
    drop(held);
    drop(IdleSleepHeldOff::hold());
}
