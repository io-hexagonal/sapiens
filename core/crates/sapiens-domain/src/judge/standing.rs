// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::{Assessment, EvidenceLeaf};

#[derive(Debug, Clone)]
pub(super) struct Standing {
    pub assessment: Assessment,
    pub reason: String,
    pub flags: Vec<String>,
    pub leaves: Vec<EvidenceLeaf>,
    pub is_user_facing: bool,
}
