// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use crate::session_evidence::OriginsWanted;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RulesFailedAgain;

impl fmt::Display for RulesFailedAgain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the rules failed again after they were restarted")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConcludeRefusal {
    NotBegun,
    OriginsWanted(OriginsWanted),
    RulesFailedAgain,
}

impl From<OriginsWanted> for ConcludeRefusal {
    fn from(wanted: OriginsWanted) -> Self {
        ConcludeRefusal::OriginsWanted(wanted)
    }
}

impl fmt::Display for ConcludeRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConcludeRefusal::NotBegun => formatter.write_str("no session was begun, so there is none to conclude"),
            ConcludeRefusal::OriginsWanted(wanted) => write!(formatter, "{wanted}. Answer with learn, then conclude"),
            ConcludeRefusal::RulesFailedAgain => write!(formatter, "{RulesFailedAgain}, so the session has no report"),
        }
    }
}
