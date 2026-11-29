// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

use adapter_windows::{
    WindowsAudioSource, WindowsCameraSource, WindowsEnvironmentSource, WindowsFocusSource, WindowsInputSource,
    WindowsNetworkFeed, WindowsProcessSource, WindowsWindowSource,
};
use sapiens_application::{JudgeSession, Poller, Ports};

pub mod consent;
pub mod open_on_this_computer;
pub mod report_file;
pub mod report_mail;
pub mod report_wording;
pub mod sealed_report;
pub mod session;
pub mod utc;

pub fn poller() -> Poller {
    let ports = Ports {
        processes: Box::new(WindowsProcessSource::new()),
        windows: Box::new(WindowsWindowSource::new()),
        input: Box::new(WindowsInputSource::new()),
        audio: Box::new(WindowsAudioSource::new()),
        cameras: Box::new(WindowsCameraSource::new()),
        focus: Box::new(WindowsFocusSource::new()),
        network: Box::new(WindowsNetworkFeed::new()),
        environment: Box::new(WindowsEnvironmentSource::new()),
    };
    Poller::new(Box::new(JudgeSession::new()), ports)
}
