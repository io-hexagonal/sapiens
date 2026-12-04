// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::duration_in_words::duration_in_words;
use crate::field_of_a_later_version::FieldOfALaterVersion;
use crate::report_version::ReportVersion;
use crate::required_nullable::required_nullable;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CameraAndMicrophone {
    pub cameras: Vec<DeviceLine>,
    pub sound_inputs: Vec<LinesOfAnApp>,
    pub programs_by_name: Vec<LinesOfAnApp>,
    pub finding: Option<CameraAndMicrophoneFinding>,
}

impl CameraAndMicrophone {
    pub fn states_nothing(&self) -> bool {
        self.cameras.is_empty()
            && self.sound_inputs.is_empty()
            && self.programs_by_name.is_empty()
            && self.finding.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CameraAndMicrophoneLevel {
    AlteredCameraOrVoice,
    Suspected,
    SoftwareDeviceUse,
}

impl CameraAndMicrophoneLevel {
    pub fn label(self) -> &'static str {
        match self {
            CameraAndMicrophoneLevel::AlteredCameraOrVoice => "Likely altered camera or voice",
            CameraAndMicrophoneLevel::Suspected => "Worth a closer look",
            CameraAndMicrophoneLevel::SoftwareDeviceUse => "Software device in use",
        }
    }

    #[cfg(test)]
    pub(crate) fn least_serious_first() -> [Self; 3] {
        [Self::SoftwareDeviceUse, Self::Suspected, Self::AlteredCameraOrVoice].map(|level| match level {
            Self::SoftwareDeviceUse | Self::Suspected | Self::AlteredCameraOrVoice => level,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SoftwareDevices {
    Camera,
    Microphone,
    CameraAndMicrophone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CameraAndMicrophoneFinding {
    pub level: CameraAndMicrophoneLevel,
    pub label: String,
    pub software_devices: SoftwareDevices,
}

impl CameraAndMicrophoneFinding {
    pub(crate) fn new(level: CameraAndMicrophoneLevel, software_devices: SoftwareDevices) -> Self {
        CameraAndMicrophoneFinding { level, label: level.label().to_string(), software_devices }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CameraAndMicrophoneFields {
    cameras: Vec<DeviceLine>,
    sound_inputs: Vec<LinesOfAnApp>,
    programs_by_name: Vec<LinesOfAnApp>,
    #[serde(default, skip_serializing_if = "FieldOfALaterVersion::is_left_out")]
    finding: FieldOfALaterVersion<CameraAndMicrophoneFinding>,
}

impl CameraAndMicrophoneFields {
    pub(crate) fn written(part: CameraAndMicrophone, version: ReportVersion) -> Self {
        CameraAndMicrophoneFields {
            cameras: part.cameras,
            sound_inputs: part.sound_inputs,
            programs_by_name: part.programs_by_name,
            finding: if version.carries_the_camera_and_microphone_finding() {
                FieldOfALaterVersion::Stated(part.finding)
            } else {
                FieldOfALaterVersion::LeftOut
            },
        }
    }

    pub(crate) fn states_its_finding(&self) -> bool {
        !self.finding.is_left_out()
    }
}

impl From<CameraAndMicrophoneFields> for CameraAndMicrophone {
    fn from(fields: CameraAndMicrophoneFields) -> Self {
        CameraAndMicrophone {
            cameras: fields.cameras,
            sound_inputs: fields.sound_inputs,
            programs_by_name: fields.programs_by_name,
            finding: fields.finding.into_value(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinesOfAnApp {
    pub app: String,
    pub lines: Vec<DeviceLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceLine {
    pub seen: String,
    #[serde(deserialize_with = "required_nullable")]
    pub measure: Option<String>,
    #[serde(deserialize_with = "required_nullable")]
    pub note: Option<String>,
}

impl DeviceLine {
    pub(crate) fn stating(seen: impl Into<String>) -> Self {
        DeviceLine { seen: seen.into(), measure: None, note: None }
    }

    pub(crate) fn lasting(self, seconds: u32) -> Self {
        DeviceLine { measure: Some(duration_in_words(seconds)), ..self }
    }

    pub(crate) fn noting(self, note: &str) -> Self {
        DeviceLine { note: Some(note.to_string()), ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_states_a_fact_and_may_carry_how_long_it_lasted_and_what_reads_the_same() {
        let line = DeviceLine::stating("The built-in camera was on");
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"seen":"The built-in camera was on","measure":null,"note":null}"#
        );
        let line = line.lasting(1690).noting("A call with the camera switched off looks the same.");
        assert_eq!(line.measure.as_deref(), Some("28m 10s"));
        assert_eq!(line.note.as_deref(), Some("A call with the camera switched off looks the same."));
    }

    #[test]
    fn labels_say_what_each_level_means() {
        assert_eq!(
            CameraAndMicrophoneLevel::least_serious_first().map(CameraAndMicrophoneLevel::label),
            ["Software device in use", "Worth a closer look", "Likely altered camera or voice"]
        );
    }

    #[test]
    fn a_finding_is_written_as_its_level_its_label_and_the_software_devices_stated() {
        let finding =
            CameraAndMicrophoneFinding::new(CameraAndMicrophoneLevel::SoftwareDeviceUse, SoftwareDevices::Microphone);
        assert_eq!(
            serde_json::to_string(&finding).unwrap(),
            r#"{"level":"softwareDeviceUse","label":"Software device in use","softwareDevices":"microphone"}"#
        );
        let finding = CameraAndMicrophoneFinding::new(
            CameraAndMicrophoneLevel::AlteredCameraOrVoice,
            SoftwareDevices::CameraAndMicrophone,
        );
        assert_eq!(
            serde_json::to_string(&finding).unwrap(),
            r#"{"level":"alteredCameraOrVoice","label":"Likely altered camera or voice","softwareDevices":"cameraAndMicrophone"}"#
        );
        assert_eq!(serde_json::to_string(&CameraAndMicrophoneLevel::Suspected).unwrap(), "\"suspected\"");
        assert_eq!(serde_json::to_string(&SoftwareDevices::Camera).unwrap(), "\"camera\"");
    }

    fn read(json: &str) -> Result<CameraAndMicrophoneFields, serde_json::Error> {
        serde_json::from_str::<CameraAndMicrophoneFields>(json)
    }

    #[test]
    fn a_finding_that_is_left_out_a_null_and_a_level_are_three_things() {
        let left_out = read(r#"{"cameras": [], "soundInputs": [], "programsByName": []}"#).unwrap();
        assert!(!left_out.states_its_finding());
        let null = read(r#"{"cameras": [], "soundInputs": [], "programsByName": [], "finding": null}"#).unwrap();
        assert!(null.states_its_finding());
        assert_eq!(CameraAndMicrophone::from(null), CameraAndMicrophone::default());
        let stated = read(
            r#"{"cameras": [], "soundInputs": [], "programsByName": [],
                "finding": {"level": "suspected", "label": "Worth a closer look", "softwareDevices": "camera"}}"#,
        )
        .unwrap();
        assert_eq!(
            CameraAndMicrophone::from(stated).finding,
            Some(CameraAndMicrophoneFinding::new(CameraAndMicrophoneLevel::Suspected, SoftwareDevices::Camera))
        );
    }

    #[test]
    fn a_part_is_written_with_its_finding_or_without_that_field_as_its_version_carries_it() {
        let written = |version| {
            serde_json::to_string(&CameraAndMicrophoneFields::written(CameraAndMicrophone::default(), version)).unwrap()
        };
        assert_eq!(
            written(ReportVersion::WithCameraAndMicrophoneFinding),
            r#"{"cameras":[],"soundInputs":[],"programsByName":[],"finding":null}"#
        );
        assert_eq!(
            written(ReportVersion::WithCameraAndMicrophone),
            r#"{"cameras":[],"soundInputs":[],"programsByName":[]}"#
        );
    }

    #[test]
    fn a_missing_or_unknown_field_is_refused_at_every_depth() {
        assert!(read(r#"{"cameras": [], "soundInputs": [], "programsByName": []}"#).is_ok());
        assert!(read(r#"{"cameras": []}"#).is_err());
        assert!(read(r#"{"soundInputs": [], "programsByName": []}"#).is_err());
        assert!(read(r#"{"cameras": [], "soundInputs": []}"#).is_err());
        assert!(read(r#"{"cameras": [], "soundInputs": [], "programsByName": [], "screens": []}"#).is_err());
        assert!(
            read(r#"{"cameras": [{"seen": "x", "measure": null}], "soundInputs": [], "programsByName": []}"#).is_err()
        );
        assert!(read(r#"{"cameras": [{"seen": "x", "note": null}], "soundInputs": [], "programsByName": []}"#).is_err());
        assert!(read(r#"{"cameras": [{"seen": "x", "measure": null, "note": null, "frames": 1}], "soundInputs": [], "programsByName": []}"#)
            .is_err());
        assert!(read(r#"{"cameras": [], "soundInputs": [{"app": "Meeting"}], "programsByName": []}"#).is_err());
        assert!(read(
            r#"{"cameras": [], "soundInputs": [{"app": "Meeting", "lines": [], "sound": "x"}], "programsByName": []}"#
        )
        .is_err());
        assert!(read(r#"{"cameras": [], "soundInputs": [], "programsByName": [{"app": "Voicemod"}]}"#).is_err());
        let with_finding = |finding: &str| {
            read(&format!(r#"{{"cameras": [], "soundInputs": [], "programsByName": [], "finding": {finding}}}"#))
        };
        assert!(with_finding(r#"{"level": "suspected", "label": "x", "softwareDevices": "camera"}"#).is_ok());
        assert!(with_finding(r#"{"level": "suspected", "label": "x"}"#).is_err());
        assert!(with_finding(r#"{"level": "suspected", "softwareDevices": "camera"}"#).is_err());
        assert!(with_finding(r#"{"label": "x", "softwareDevices": "camera"}"#).is_err());
        assert!(with_finding(r#"{"level": "aiUse", "label": "x", "softwareDevices": "camera"}"#).is_err());
        assert!(with_finding(r#"{"level": "suspected", "label": "x", "softwareDevices": "speaker"}"#).is_err());
        assert!(
            with_finding(r#"{"level": "suspected", "label": "x", "softwareDevices": "camera", "score": 1}"#).is_err()
        );
    }

    #[test]
    fn a_part_with_no_camera_line_no_sound_input_no_program_by_name_and_no_finding_states_nothing() {
        assert!(CameraAndMicrophone::default().states_nothing());
        let with_a_camera =
            CameraAndMicrophone { cameras: vec![DeviceLine::stating("x")], ..CameraAndMicrophone::default() };
        assert!(!with_a_camera.states_nothing());
        let with_a_microphone = CameraAndMicrophone {
            sound_inputs: vec![LinesOfAnApp { app: "Meeting".into(), lines: vec![] }],
            ..CameraAndMicrophone::default()
        };
        assert!(!with_a_microphone.states_nothing());
        let with_a_program_by_name = CameraAndMicrophone {
            programs_by_name: vec![LinesOfAnApp { app: "Voicemod".into(), lines: vec![] }],
            ..CameraAndMicrophone::default()
        };
        assert!(!with_a_program_by_name.states_nothing());
        let with_a_finding = CameraAndMicrophone {
            finding: Some(CameraAndMicrophoneFinding::new(
                CameraAndMicrophoneLevel::SoftwareDeviceUse,
                SoftwareDevices::Camera,
            )),
            ..CameraAndMicrophone::default()
        };
        assert!(!with_a_finding.states_nothing());
    }
}
