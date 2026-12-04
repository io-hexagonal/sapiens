// SPDX-License-Identifier: AGPL-3.0-only
use crate::machine::console;

#[derive(Debug)]
pub struct ConsoleClosing;

impl ConsoleClosing {
    pub fn watch() -> Self {
        console::start_watching();
        ConsoleClosing
    }

    pub fn was_asked(&self) -> bool {
        console::was_asked()
    }

    pub fn was_interrupted_since_it_was_last_asked(&self) -> bool {
        console::was_interrupted_since_it_was_last_asked()
    }

    pub fn let_it_close(&self) {
        console::let_it_close();
    }
}
