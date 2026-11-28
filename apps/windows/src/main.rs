// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    let mut poller = sapiens_windows::poller();
    poller.start_without_an_opening();
    let mut output = std::io::stdout().lock();
    loop {
        sleep(Duration::from_secs(1));
        let evidence = poller.tick();
        let Ok(line) = serde_json::to_string(&evidence) else { continue };
        let has_no_reader_left = writeln!(output, "{line}").is_err();
        if has_no_reader_left {
            return;
        }
    }
}
