// SPDX-License-Identifier: AGPL-3.0-only

//! The evidence rules. Nothing in this crate reads from the machine: a host describes one
//! second of what it saw in a [`SecondSnapshot`], and the [`EvidenceJudge`] answers with a
//! verdict per app. The types carry `serde` derives so that any host can pass them as JSON.

mod evidence;
mod judge;
mod signatures;
mod snapshot;

pub use evidence::{
    AiFinding, AppEvidence, Assessment, EvidenceLeaf, Level, Provenance, Report, Signature, TotalSeconds,
};
pub use judge::EvidenceJudge;
pub use snapshot::{ConnectionBurst, InputCounts, SecondSnapshot, SessionContext, WindowFact};
