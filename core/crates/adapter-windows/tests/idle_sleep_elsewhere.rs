// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
#![cfg(not(windows))]
use adapter_windows::IdleSleepHeldOff;

#[test]
fn on_another_system_holding_off_idle_sleep_and_letting_it_go_do_not_fail() {
    let held = IdleSleepHeldOff::hold();
    drop(held);
    drop(IdleSleepHeldOff::hold());
}

#[test]
fn idle_sleep_is_held_off_on_the_thread_that_holds_it_until_its_last_hold_is_let_go() {
    assert!(!IdleSleepHeldOff::is_held_on_this_thread());
    let outer = IdleSleepHeldOff::hold();
    let inner = IdleSleepHeldOff::hold();
    assert!(std::thread::spawn(|| !IdleSleepHeldOff::is_held_on_this_thread()).join().unwrap());
    drop(inner);
    assert!(IdleSleepHeldOff::is_held_on_this_thread());
    drop(outer);
    assert!(!IdleSleepHeldOff::is_held_on_this_thread());
}
