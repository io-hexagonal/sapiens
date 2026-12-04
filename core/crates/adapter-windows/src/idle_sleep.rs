// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::Cell;
use std::marker::PhantomData;

use crate::machine::power;

thread_local! {
    static HOLDS_ON_THIS_THREAD: Cell<usize> = const { Cell::new(0) };
}

#[derive(Debug)]
#[must_use = "idle sleep is held off only while the value lives"]
pub struct IdleSleepHeldOff {
    held_for_the_thread_that_made_it: PhantomData<*const ()>,
}

impl IdleSleepHeldOff {
    pub fn hold() -> Self {
        power::hold_off_idle_sleep();
        HOLDS_ON_THIS_THREAD.set(HOLDS_ON_THIS_THREAD.get().saturating_add(1));
        IdleSleepHeldOff { held_for_the_thread_that_made_it: PhantomData }
    }

    pub fn is_held_on_this_thread() -> bool {
        HOLDS_ON_THIS_THREAD.get() > 0
    }
}

impl Drop for IdleSleepHeldOff {
    fn drop(&mut self) {
        let holds_left = HOLDS_ON_THIS_THREAD.get().saturating_sub(1);
        HOLDS_ON_THIS_THREAD.set(holds_left);
        if holds_left == 0 {
            power::let_the_machine_sleep_when_idle();
        }
    }
}
