// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

use adapter_windows::{
    WindowsAudioSource, WindowsCameraSource, WindowsEnvironmentSource, WindowsFocusSource, WindowsInputSource,
    WindowsNetworkFeed, WindowsProcessSource, WindowsWindowSource,
};
use sapiens_application::{JudgeSession, Poller, Ports};

use crate::clock_of_this_computer::ClockOfThisComputer;
use crate::console_of_this_computer::ConsoleOfThisComputer;
use crate::desktop_of_this_computer::DesktopOfThisComputer;
use crate::host::{Host, Outcome};

pub mod consent;
pub mod console_wording;
pub mod host;
pub mod report_file;
pub mod report_mail;
pub mod report_wording;
pub mod sealed_report;
pub mod session;
pub mod this_build;

mod clock_of_this_computer;
mod console_of_this_computer;
mod desktop_of_this_computer;
mod utc_in_words;

const ADDRESS_OF_THE_SITE_STATED_WHEN_IT_WAS_BUILT: Option<&str> = option_env!("SAPIENS_SITE_ADDRESS");
const BUILD_STATED_WHEN_IT_WAS_BUILT: Option<&str> = option_env!("SAPIENS_BUILD");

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

pub fn run_on_this_computer(link: Option<&str>) -> Outcome {
    let mut console = ConsoleOfThisComputer::open();
    let outcome = Host {
        console: &mut console,
        clock: &mut ClockOfThisComputer::started_now(),
        desktop: &mut DesktopOfThisComputer,
        start_observing: &mut poller,
        folders_to_save_in: report_file::folders_to_try(),
        site_address: ADDRESS_OF_THE_SITE_STATED_WHEN_IT_WAS_BUILT,
        build: BUILD_STATED_WHEN_IT_WAS_BUILT,
    }
    .run_from_the_link(link);
    console.let_it_close();
    outcome
}
