// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

const KNOWN_INVITATION_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct InvitationVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownInvitationVersion(u32);

impl fmt::Display for UnknownInvitationVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "version {} is not known: only version {KNOWN_INVITATION_VERSION} is read", self.0)
    }
}

impl TryFrom<u32> for InvitationVersion {
    type Error = UnknownInvitationVersion;

    fn try_from(version: u32) -> Result<Self, Self::Error> {
        if version == KNOWN_INVITATION_VERSION {
            Ok(InvitationVersion)
        } else {
            Err(UnknownInvitationVersion(version))
        }
    }
}

impl From<InvitationVersion> for u32 {
    fn from(_: InvitationVersion) -> u32 {
        KNOWN_INVITATION_VERSION
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_one_is_read_and_written_as_the_number_one() {
        assert_eq!(serde_json::from_str::<InvitationVersion>("1").unwrap(), InvitationVersion);
        assert_eq!(serde_json::to_string(&InvitationVersion).unwrap(), "1");
    }

    #[test]
    fn every_other_version_is_refused() {
        for other in ["0", "2", "-1", "1.5", "\"1\"", "null"] {
            assert!(serde_json::from_str::<InvitationVersion>(other).is_err(), "{other}");
        }
        let refusal = serde_json::from_str::<InvitationVersion>("2").unwrap_err().to_string();
        assert!(refusal.contains("version 2 is not known"), "{refusal}");
    }
}
