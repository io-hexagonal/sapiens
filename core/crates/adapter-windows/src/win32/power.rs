// SPDX-License-Identifier: AGPL-3.0-only
use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};

pub(crate) fn hold_off_idle_sleep() {
    // SAFETY: the call takes flags by value and answers with the state the thread had, or nothing when it failed.
    let _ = unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
}

pub(crate) fn let_the_machine_sleep_when_idle() {
    // SAFETY: as for the call that held sleep off.
    let _ = unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
}
