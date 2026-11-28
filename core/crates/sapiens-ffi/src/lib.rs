// SPDX-License-Identifier: AGPL-3.0-only

//! Driving adapter: an evidence session for hosts that are not written in Rust.
//!
//! The host passes JSON and gets JSON back, through a handful of C functions. JSON keeps the
//! boundary to two string types, so a host needs no generated bindings: it encodes the
//! snapshot with whatever JSON library it has. The field names are the camelCase names of
//! the types in `sapiens-domain`.
//!
//! This crate knows the session only through its port, so it cannot reach into the rules.

mod invitation_link;
mod json;
mod raw;

pub use invitation_link::{
    invitation_from_link, invitation_link_that_opens_the_app, invitation_link_the_interviewer_sends,
};
pub use json::{begin_json, conclude_json, invitation_from_link_json, learn_json, observe_json};
pub use raw::{
    begin_raw, conclude_raw, free_session, free_string, into_raw, invitation_from_link_raw, learn_raw, observe_raw,
    reset_raw, SessionHandle,
};
