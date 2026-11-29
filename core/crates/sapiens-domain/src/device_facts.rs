// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::required_nullable::required_nullable;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeclaredDeviceKind {
    BuiltIn,
    External,
    Phone,
    Software,
    Combined,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceProvider {
    pub identifier: String,
    #[serde(default)]
    pub maker: Option<String>,
    pub is_part_of_the_operating_system: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SoundInput {
    pub app: String,
    pub declared_kind: DeclaredDeviceKind,
    #[serde(default)]
    pub provider: Option<DeviceProvider>,
    #[serde(default)]
    pub is_also_a_sound_output_of_the_app: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Camera {
    pub declared_kind: DeclaredDeviceKind,
    #[serde(default)]
    pub provider: Option<DeviceProvider>,
    #[serde(deserialize_with = "required_nullable")]
    pub is_in_use: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_input_states_its_app_and_the_kind_it_declares_and_nothing_else_unless_read() {
        let device: SoundInput = serde_json::from_str(r#"{"app": "Meeting", "declaredKind": "builtIn"}"#).unwrap();
        assert_eq!(
            device,
            SoundInput {
                app: "Meeting".into(),
                declared_kind: DeclaredDeviceKind::BuiltIn,
                provider: None,
                is_also_a_sound_output_of_the_app: false
            }
        );
        let also_an_output: SoundInput = serde_json::from_str(
            r#"{"app": "Meeting", "declaredKind": "software", "isAlsoASoundOutputOfTheApp": true}"#,
        )
        .unwrap();
        assert!(also_an_output.is_also_a_sound_output_of_the_app);
        assert!(serde_json::from_str::<SoundInput>(r#"{"app": "Meeting"}"#).is_err());
        assert!(serde_json::from_str::<SoundInput>(r#"{"declaredKind": "builtIn"}"#).is_err());
    }

    #[test]
    fn a_camera_must_say_whether_it_is_in_use_or_that_this_is_not_known() {
        let camera: Camera = serde_json::from_str(r#"{"declaredKind": "external", "isInUse": true}"#).unwrap();
        assert!(camera.is_in_use == Some(true) && camera.provider.is_none());
        let not_known: Camera = serde_json::from_str(r#"{"declaredKind": "software", "isInUse": null}"#).unwrap();
        assert_eq!(not_known.is_in_use, None);
        assert_eq!(serde_json::to_value(&not_known).unwrap()["isInUse"], serde_json::Value::Null);
        let refusal = serde_json::from_str::<Camera>(r#"{"declaredKind": "external"}"#).unwrap_err();
        assert!(refusal.to_string().contains("isInUse"), "{refusal}");
    }

    #[test]
    fn a_provider_must_say_whether_it_is_a_part_of_the_operating_system() {
        let provider: DeviceProvider =
            serde_json::from_str(r#"{"identifier": "com.example.camera", "isPartOfTheOperatingSystem": false}"#)
                .unwrap();
        assert_eq!(provider.maker, None);
        let refusal = serde_json::from_str::<DeviceProvider>(r#"{"identifier": "com.example.camera"}"#).unwrap_err();
        assert!(refusal.to_string().contains("isPartOfTheOperatingSystem"), "{refusal}");
    }

    #[test]
    fn every_declared_kind_is_written_in_the_words_of_the_wire_and_no_other_is_read() {
        let kinds: Vec<DeclaredDeviceKind> =
            serde_json::from_str(r#"["builtIn", "external", "phone", "software", "combined", "unknown"]"#).unwrap();
        assert_eq!(kinds.len(), 6);
        assert!(serde_json::from_str::<DeclaredDeviceKind>(r#""virtual""#).is_err());
        assert!(
            serde_json::from_str::<Camera>(r#"{"declaredKind": "external", "isInUse": true, "frames": 3}"#).is_err()
        );
    }

    #[test]
    fn the_name_of_a_device_is_not_a_fact_the_rules_take_because_it_can_hold_the_name_of_a_person() {
        let camera = r#"{"declaredKind": "phone", "isInUse": true, "name": "Dana's iPhone Camera"}"#;
        assert!(serde_json::from_str::<Camera>(camera).unwrap_err().to_string().contains("name"));
        let sound_input = r#"{"app": "Meeting", "declaredKind": "external", "name": "Dana's AirPods"}"#;
        assert!(serde_json::from_str::<SoundInput>(sound_input).unwrap_err().to_string().contains("name"));
    }
}
