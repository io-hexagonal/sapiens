// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

use std::process::ExitCode;

use sapiens_windows::host::Outcome;

fn main() -> ExitCode {
    match sapiens_windows::run_on_this_computer(std::env::args().nth(1).as_deref()) {
        Outcome::NothingWasObserved | Outcome::ReportSaved(_) => ExitCode::SUCCESS,
        Outcome::NoSessionWasStarted | Outcome::ReportNotSaved => ExitCode::FAILURE,
    }
}
