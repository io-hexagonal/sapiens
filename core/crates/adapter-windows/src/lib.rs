// SPDX-License-Identifier: AGPL-3.0-only

//! Driven adapters for Windows: how Sapiens reads a Windows machine.
//!
//! # Status: inception
//!
//! Every driven port has its adapter here, with its place in the architecture settled, and
//! none of them reads Windows yet. Until a reading is written, an adapter answers with the
//! honest "nothing could be observed": no windows, no processes, no connections, and a
//! network feed that says it is not receiving. The rules turn that into a blind-spot note,
//! so a host built on this crate today says plainly that it cannot see, and never reports a
//! clean machine it did not look at.
//!
//! # How to take it from here
//!
//! Work one port at a time. Each module below names the Windows facility that is the
//! natural starting point for it. Those are leads to verify, not decisions: confirm each
//! against the documentation and on a real machine before relying on it.
//!
//! 1. Replace one adapter's body with a real reading. Keep the type, its `new` and the
//!    trait it implements, so the host does not change.
//! 2. Put anything that only compiles on Windows behind `#[cfg(windows)]`, and keep the
//!    "nothing observed" answer for other systems, so the workspace still builds and its
//!    tests still run everywhere.
//! 3. Follow the naming rule the ports ask for: one name per app, used by every adapter, so
//!    that windows, connections, audio and processor use land on the same app. Decide that
//!    rule once, in [`process_source`], and have the other adapters ask it.
//! 4. Run `sh scripts/check.sh core`. The architecture test fails if this crate reaches for
//!    the application layer, another adapter, or a third-party crate nobody has reviewed.
//!
//! The rules that judge what these adapters report live in `sapiens-domain` and are the same
//! on every system. Nothing about the verdicts belongs in this crate.
//!
//! # What the rules need most
//!
//! Not every port matters equally. In the order the rules lean on them:
//!
//! 1. [`window_source`]: which windows are on screen, and which hide from capture.
//! 2. [`process_source`]: which app a process belongs to, and where the app comes from.
//! 3. [`network_feed`]: which app opened a connection, and to where.
//! 4. [`audio_source`], [`focus_source`], [`input_source`]: who listens, and who the user is typing into.
//! 5. [`environment_source`]: what about the machine limits all of the above.

pub mod audio_source;
pub mod environment_source;
pub mod focus_source;
pub mod input_source;
pub mod network_feed;
pub mod process_source;
pub mod window_source;

pub use audio_source::WindowsAudioSource;
pub use environment_source::WindowsEnvironmentSource;
pub use focus_source::WindowsFocusSource;
pub use input_source::WindowsInputSource;
pub use network_feed::WindowsNetworkFeed;
pub use process_source::WindowsProcessSource;
pub use window_source::WindowsWindowSource;
