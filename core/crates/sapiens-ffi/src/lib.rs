// SPDX-License-Identifier: AGPL-3.0-only

//! Driving adapter: an evidence session for hosts that are not written in Rust.
//!
//! The host passes JSON and gets JSON back, through a handful of C functions. JSON keeps the
//! boundary to two string types, so a host needs no generated bindings: it encodes the
//! snapshot with whatever JSON library it has. The field names are the camelCase names of
//! the types in `sapiens-domain`.
//!
//! Requests and replies:
//!
//! ```text
//! observe  {"snapshot": SecondSnapshot, "context": SessionContext}   ->  {"report": Report}
//! learn    {"origins": {"App name": Provenance, ...}}                ->  {"report": Report}
//! any failure                                                         ->  {"error": "what went wrong"}
//! ```
//!
//! This crate knows the session only through its port, so it cannot reach into the rules.

mod json;
mod raw;

pub use json::{learn_json, observe_json};
pub use raw::{free_session, free_string, into_raw, learn_raw, observe_raw, reset_raw, SessionHandle};
