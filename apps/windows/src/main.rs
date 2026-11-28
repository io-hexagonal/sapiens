// SPDX-License-Identifier: AGPL-3.0-only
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
        let Ok(line) = serde_json::to_string(&report) else { continue };
        let has_no_reader_left = writeln!(output, "{line}").is_err();
        if has_no_reader_left {
            return;
        }
    }
}
