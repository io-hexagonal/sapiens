// SPDX-License-Identifier: AGPL-3.0-only

//! The ports: the two sides of the evidence rules.
//!
//! * [`driving`] is what a host may ask of the rules.
//! * [`driven`] is what the rules need from the machine, and nothing about how to get it.
//!   Each operating system supplies one adapter per driven port.

pub mod driven;
pub mod driving;
