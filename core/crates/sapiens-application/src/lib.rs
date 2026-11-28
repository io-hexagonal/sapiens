// SPDX-License-Identifier: AGPL-3.0-only

//! The use cases: a session that runs the rules, and a poller that feeds it from the driven ports.

mod poller;
mod session;

pub use poller::{Poller, Ports};
pub use session::JudgeSession;
