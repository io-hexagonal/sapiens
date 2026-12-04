// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

mod expectations;
pub mod invitation_links;
mod machine;
mod report_expectations;
mod scenario;

pub use expectations::{Expectation, Expectations, ExpectedEvidence, ExpectedFinding};
pub use machine::ReplayMachine;
pub use report_expectations::{
    ExpectedCameraAndMicrophone, ExpectedCameraAndMicrophoneFinding, ExpectedDeviceLine, ExpectedLinesOfAnApp,
    ReportExpectations, ReportedAppExpectation,
};
pub use scenario::{Frame, Scenario, Step};
