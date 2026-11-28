// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConcludeRefusal {
    NotBegun,
    OriginsWanted(Vec<String>),
}

impl fmt::Display for ConcludeRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConcludeRefusal::NotBegun => formatter.write_str("no session was begun, so there is none to conclude"),
            ConcludeRefusal::OriginsWanted(apps) => write!(
                formatter,
                "findings are withheld until the origin of these apps is known: {}. Answer with learn, then conclude",
                apps.join(", ")
            ),
        }
    }
}
