// SPDX-License-Identifier: AGPL-3.0-only
#![deny(unsafe_code, clippy::undocumented_unsafe_blocks)]

mod audio_source;
mod camera_source;
mod console_closing;
mod environment_source;
mod focus_source;
mod idle_sleep;
mod input_source;
mod launcher;
mod network_feed;
mod origins_of_apps;
mod process_source;
mod processor_share;
mod program;
mod program_file;
mod running_process;
mod signature_in_the_file;
mod window_source;

#[cfg(any(windows, test))]
mod firmware;
#[cfg(any(windows, test))]
mod key_press;
#[cfg(any(windows, test))]
mod window_reading;

#[cfg(not(windows))]
mod nothing_observed;
#[cfg(windows)]
#[allow(unsafe_code, reason = "the calls to Windows are unsafe, and this module is the one place that makes them")]
mod win32;

#[cfg(not(windows))]
use nothing_observed as machine;
#[cfg(windows)]
use win32 as machine;

pub use audio_source::WindowsAudioSource;
pub use camera_source::WindowsCameraSource;
pub use console_closing::ConsoleClosing;
pub use environment_source::WindowsEnvironmentSource;
pub use focus_source::WindowsFocusSource;
pub use idle_sleep::IdleSleepHeldOff;
pub use input_source::WindowsInputSource;
pub use network_feed::WindowsNetworkFeed;
pub use process_source::WindowsProcessSource;
pub use window_source::WindowsWindowSource;
