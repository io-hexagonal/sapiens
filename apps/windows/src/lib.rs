// SPDX-License-Identifier: AGPL-3.0-only

//! The Windows host: the composition root for Windows.
//!
//! This is the one place that knows both the application layer and the Windows adapters.
//! It hands one adapter to every driven port and gets back a [`Poller`], which reads the
//! machine and judges it once per call. A user interface for Windows is built on top of
//! this crate and shows the reports; it never talks to the adapters or the rules directly.
//!
//! The macOS app plays the same role for macOS, in Swift, through the C interface in
//! `sapiens-ffi`. A host written in Rust needs no such bridge.

use adapter_windows::{
    WindowsAudioSource, WindowsEnvironmentSource, WindowsFocusSource, WindowsInputSource, WindowsNetworkFeed,
    WindowsProcessSource, WindowsWindowSource,
};
use sapiens_application::{JudgeSession, Poller, Ports};

/// The evidence rules, reading this machine through the Windows adapters.
pub fn poller() -> Poller {
    let ports = Ports {
        processes: Box::new(WindowsProcessSource::new()),
        windows: Box::new(WindowsWindowSource::new()),
        input: Box::new(WindowsInputSource::new()),
        audio: Box::new(WindowsAudioSource::new()),
        focus: Box::new(WindowsFocusSource::new()),
        network: Box::new(WindowsNetworkFeed::new()),
        environment: Box::new(WindowsEnvironmentSource::new()),
    };
    Poller::new(Box::new(JudgeSession::new()), ports)
}
