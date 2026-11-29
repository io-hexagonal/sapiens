// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::required_nullable::required_nullable;
use crate::wording::short_duration;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CameraAndMicrophone {
    pub cameras: Vec<DeviceLine>,
    pub sound_inputs: Vec<LinesOfAnApp>,
    pub programs_by_name: Vec<LinesOfAnApp>,
}

impl CameraAndMicrophone {
    pub fn states_nothing(&self) -> bool {
        self.cameras.is_empty() && self.sound_inputs.is_empty() && self.programs_by_name.is_empty()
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
        DeviceLine { measure: Some(short_duration(seconds)), ..self }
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
        let line = DeviceLine::stating("The built-in camera was in use on this computer");
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"seen":"The built-in camera was in use on this computer","measure":null,"note":null}"#
        );
        let line = line.lasting(1690).noting("A call with the camera off reads the same.");
        assert_eq!(line.measure.as_deref(), Some("28m 10s"));
        assert_eq!(line.note.as_deref(), Some("A call with the camera off reads the same."));
    }

    #[test]
    fn a_missing_or_unknown_field_is_refused_at_every_depth() {
        let read = |json: &str| serde_json::from_str::<CameraAndMicrophone>(json);
        assert_eq!(
            read(r#"{"cameras": [], "soundInputs": [], "programsByName": []}"#).unwrap(),
            CameraAndMicrophone::default()
        );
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
    }

    #[test]
    fn a_part_with_no_camera_line_no_sound_input_and_no_program_by_name_states_nothing() {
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
    }
}
