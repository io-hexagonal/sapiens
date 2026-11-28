// SPDX-License-Identifier: AGPL-3.0-only

//! Runs the rules once a second and prints each report as one line of JSON.
//!
//! This is the smallest possible host: enough to watch the adapters take shape while they
//! are being written, and the starting point for a real user interface. Stop it with Ctrl-C.

use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    let mut poller = sapiens_windows::poller();
    poller.start();
    let mut output = std::io::stdout().lock();
    loop {
        sleep(Duration::from_secs(1));
        let report = poller.tick();
        // A report is plain data and always becomes JSON. If nobody is reading any more, stop.
        let Ok(line) = serde_json::to_string(&report) else { continue };
        if writeln!(output, "{line}").is_err() {
            return;
        }
    }
}
