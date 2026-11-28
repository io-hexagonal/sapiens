// SPDX-License-Identifier: AGPL-3.0-only

//! How an app stands as of its latest second.

use crate::evidence::{Assessment, EvidenceLeaf};

/// The part of a verdict that depends only on what was observed, worked out once per second.
#[derive(Debug, Clone)]
pub(super) struct Standing {
    pub assessment: Assessment,
    pub reason: String,
    pub flags: Vec<String>,
    pub leaves: Vec<EvidenceLeaf>,
    pub is_user_facing: bool,
    pub reacts_to_input: bool,
}
