// SPDX-License-Identifier: AGPL-3.0-only

//! Driven adapter: a recorded session played back through the ports.
//!
//! A [`Scenario`] is a JSON file that describes a session second by second and says what the
//! verdict should be. [`ReplayMachine`] stands in for the operating system: it answers every
//! driven port from the scenario. The same files are run by the macOS app's tests through the
//! C interface, so the two ways into the rules are held to the same answers.

mod expectations;
mod machine;
mod report_expectations;
mod scenario;

pub use expectations::{Expectation, Expectations, ExpectedAi, ExpectedEvidence};
pub use machine::ReplayMachine;
pub use report_expectations::{ReportExpectations, ReportedAppExpectation};
pub use scenario::{Frame, Scenario, Step};
