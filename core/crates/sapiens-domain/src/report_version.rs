// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

const FIRST_VERSION: u32 = 1;
const VERSION_WITH_CAMERA_AND_MICROPHONE: u32 = 2;
const VERSION_WITH_CAMERA_AND_MICROPHONE_FINDING: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub enum ReportVersion {
    First,
    WithCameraAndMicrophone,
    WithCameraAndMicrophoneFinding,
}

impl ReportVersion {
    pub fn carries_the_camera_and_microphone_part(self) -> bool {
        match self {
            ReportVersion::First => false,
            ReportVersion::WithCameraAndMicrophone | ReportVersion::WithCameraAndMicrophoneFinding => true,
        }
    }

    pub fn carries_the_camera_and_microphone_finding(self) -> bool {
        match self {
            ReportVersion::First | ReportVersion::WithCameraAndMicrophone => false,
            ReportVersion::WithCameraAndMicrophoneFinding => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownReportVersion(u32);

impl fmt::Display for UnknownReportVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "version {} is not known: versions {FIRST_VERSION}, {VERSION_WITH_CAMERA_AND_MICROPHONE} and \
             {VERSION_WITH_CAMERA_AND_MICROPHONE_FINDING} are read",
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
            VERSION_WITH_CAMERA_AND_MICROPHONE_FINDING => Ok(ReportVersion::WithCameraAndMicrophoneFinding),
            other => Err(UnknownReportVersion(other)),
        }
    }
}

impl From<ReportVersion> for u32 {
    fn from(version: ReportVersion) -> u32 {
        match version {
            ReportVersion::First => FIRST_VERSION,
            ReportVersion::WithCameraAndMicrophone => VERSION_WITH_CAMERA_AND_MICROPHONE,
            ReportVersion::WithCameraAndMicrophoneFinding => VERSION_WITH_CAMERA_AND_MICROPHONE_FINDING,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_one_two_and_three_are_read_and_written_back_as_the_number_they_were() {
        assert_eq!(serde_json::from_str::<ReportVersion>("1").unwrap(), ReportVersion::First);
        assert_eq!(serde_json::from_str::<ReportVersion>("2").unwrap(), ReportVersion::WithCameraAndMicrophone);
        assert_eq!(serde_json::from_str::<ReportVersion>("3").unwrap(), ReportVersion::WithCameraAndMicrophoneFinding);
        assert_eq!(serde_json::to_string(&ReportVersion::First).unwrap(), "1");
        assert_eq!(serde_json::to_string(&ReportVersion::WithCameraAndMicrophone).unwrap(), "2");
        assert_eq!(serde_json::to_string(&ReportVersion::WithCameraAndMicrophoneFinding).unwrap(), "3");
    }

    #[test]
    fn version_one_carries_no_camera_and_microphone_part_two_carries_it_and_three_carries_its_finding_too() {
        let carried = |version: ReportVersion| {
            (version.carries_the_camera_and_microphone_part(), version.carries_the_camera_and_microphone_finding())
        };
        assert_eq!(carried(ReportVersion::First), (false, false));
        assert_eq!(carried(ReportVersion::WithCameraAndMicrophone), (true, false));
        assert_eq!(carried(ReportVersion::WithCameraAndMicrophoneFinding), (true, true));
    }

    #[test]
    fn every_other_version_is_refused() {
        for other in ["0", "4", "-1", "1.5", "\"2\"", "\"3\"", "null"] {
            assert!(serde_json::from_str::<ReportVersion>(other).is_err(), "{other}");
        }
        let refusal = serde_json::from_str::<ReportVersion>("4").unwrap_err().to_string();
        assert!(refusal.contains("version 4 is not known: versions 1, 2 and 3 are read"), "{refusal}");
    }
}
