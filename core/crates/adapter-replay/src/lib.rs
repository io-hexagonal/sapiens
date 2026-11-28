// SPDX-License-Identifier: AGPL-3.0-only

//! Driven adapter: a recorded session played back through the ports.
//!
//! A [`Scenario`] is a JSON file that describes a session second by second and says what the
//! verdict should be. [`ReplayMachine`] stands in for the operating system: it answers every
//! driven port from the scenario. The same files are run by the macOS app's tests through the
//! C interface, so the two ways into the rules are held to the same answers.

mod machine;
mod scenario;

pub use machine::ReplayMachine;
pub use scenario::{Expectation, Expectations, ExpectedAi, Frame, Scenario, Step};
