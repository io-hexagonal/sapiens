// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

const FIRST_VERSION: u32 = 1;
const VERSION_WITH_CAMERA_AND_MICROPHONE: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub enum ReportVersion {
    First,
    WithCameraAndMicrophone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownReportVersion(u32);

impl fmt::Display for UnknownReportVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "version {} is not known: versions {FIRST_VERSION} and {VERSION_WITH_CAMERA_AND_MICROPHONE} are read",
            self.0
        )
    }
}

impl TryFrom<u32> for ReportVersion {
    type Error = UnknownReportVersion;

    fn try_from(version: u32) -> Result<Self, Self::Error> {
        match version {
            FIRST_VERSION => Ok(ReportVersion::First),
            VERSION_WITH_CAMERA_AND_MICROPHONE => Ok(ReportVersion::WithCameraAndMicrophone),
            other => Err(UnknownReportVersion(other)),
        }
    }
}

impl From<ReportVersion> for u32 {
    fn from(version: ReportVersion) -> u32 {
        match version {
            ReportVersion::First => FIRST_VERSION,
            ReportVersion::WithCameraAndMicrophone => VERSION_WITH_CAMERA_AND_MICROPHONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_one_and_two_are_read_and_written_back_as_the_number_they_were() {
        assert_eq!(serde_json::from_str::<ReportVersion>("1").unwrap(), ReportVersion::First);
        assert_eq!(serde_json::from_str::<ReportVersion>("2").unwrap(), ReportVersion::WithCameraAndMicrophone);
        assert_eq!(serde_json::to_string(&ReportVersion::First).unwrap(), "1");
        assert_eq!(serde_json::to_string(&ReportVersion::WithCameraAndMicrophone).unwrap(), "2");
    }

    #[test]
    fn every_other_version_is_refused() {
        for other in ["0", "3", "-1", "1.5", "\"2\"", "null"] {
            assert!(serde_json::from_str::<ReportVersion>(other).is_err(), "{other}");
        }
        let refusal = serde_json::from_str::<ReportVersion>("3").unwrap_err().to_string();
        assert!(refusal.contains("version 3 is not known: versions 1 and 2 are read"), "{refusal}");
    }
}
