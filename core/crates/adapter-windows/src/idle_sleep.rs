// SPDX-License-Identifier: AGPL-3.0-only
use std::marker::PhantomData;

use crate::machine::power;

#[derive(Debug)]
#[must_use = "idle sleep is held off only while the value lives"]
pub struct IdleSleepHeldOff {
    held_for_the_thread_that_made_it: PhantomData<*const ()>,
}

impl IdleSleepHeldOff {
    pub fn hold() -> Self {
        power::hold_off_idle_sleep();
        IdleSleepHeldOff { held_for_the_thread_that_made_it: PhantomData }
    }
}

impl Drop for IdleSleepHeldOff {
    fn drop(&mut self) {
        power::let_the_machine_sleep_when_idle();
    }
}
