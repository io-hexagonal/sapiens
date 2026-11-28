// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::{Surface, Usage};

#[derive(Debug, Clone)]
pub(super) struct Standing {
    pub usage: Usage,
    pub reason: String,
    pub flags: Vec<String>,
    pub surfaces: Vec<Surface>,
    pub is_user_facing: bool,
}
