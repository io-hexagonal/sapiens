// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::device_facts::{Camera, SoundInput};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct WindowFact {
    pub app: String,
    pub width: f64,
    pub height: f64,
    pub alpha: f64,
    pub is_normal_level: bool,
    pub is_hidden_from_capture: bool,
}

impl Default for WindowFact {
    fn default() -> Self {
        WindowFact {
            app: String::new(),
            width: 0.0,
            height: 0.0,
            alpha: 1.0,
            is_normal_level: true,
            is_hidden_from_capture: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct InputCounts {
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ConnectionBurst {
    pub count: u32,
    pub destinations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SecondSnapshot {
    #[serde(default)]
    pub cpu_by_app: BTreeMap<String, f64>,
    #[serde(default)]
    pub windows: Vec<WindowFact>,
    #[serde(default)]
    pub apps_of_off_screen_windows_hidden_from_capture: Vec<String>,
    #[serde(default)]
    pub focused_app: Option<String>,
    #[serde(default)]
    pub seconds_since_the_last_input: u32,
    #[serde(default)]
    pub input: InputCounts,
    #[serde(default)]
    pub playing_apps: Vec<String>,
    #[serde(default)]
    pub microphone_apps: Vec<String>,
    #[serde(default)]
    pub sound_inputs: Vec<SoundInput>,
    #[serde(default)]
    pub cameras: Vec<Camera>,
    #[serde(default)]
    pub connections: BTreeMap<String, ConnectionBurst>,
    #[serde(default)]
    pub connections_of_programs_that_could_not_be_named: u32,
    #[serde(default)]
    pub seconds_not_observed_before_this_one: u32,
    pub is_network_visible: bool,
}

impl SecondSnapshot {
    pub fn quiet_with_the_network_in_view() -> Self {
        SecondSnapshot {
            cpu_by_app: BTreeMap::new(),
            windows: Vec::new(),
            apps_of_off_screen_windows_hidden_from_capture: Vec::new(),
            focused_app: None,
            seconds_since_the_last_input: 0,
            input: InputCounts::default(),
            playing_apps: Vec::new(),
            microphone_apps: Vec::new(),
            sound_inputs: Vec::new(),
            cameras: Vec::new(),
            connections: BTreeMap::new(),
            connections_of_programs_that_could_not_be_named: 0,
            seconds_not_observed_before_this_one: 0,
            is_network_visible: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_that_states_only_its_coverage_is_a_quiet_second() {
        let snapshot: SecondSnapshot = serde_json::from_str(r#"{"isNetworkVisible": true}"#).unwrap();
        assert_eq!(snapshot, SecondSnapshot::quiet_with_the_network_in_view());
    }

    #[test]
    fn a_snapshot_that_does_not_say_whether_the_network_was_in_view_is_refused() {
        let refusal = serde_json::from_str::<SecondSnapshot>(r#"{"focusedApp": "Editor"}"#).unwrap_err();
        assert!(refusal.to_string().contains("isNetworkVisible"), "{refusal}");
    }

    #[test]
    fn a_snapshot_carries_the_sound_inputs_of_each_listening_app_and_the_cameras() {
        let snapshot: SecondSnapshot = serde_json::from_str(
            r#"{"isNetworkVisible": true,
                "soundInputs": [{"app": "Meeting", "declaredKind": "software",
                    "provider": {"identifier": "com.example.audio", "maker": "Example", "isPartOfTheOperatingSystem": false}}],
                "cameras": [{"declaredKind": "builtIn", "isInUse": true}]}"#,
        )
        .unwrap();
        assert_eq!(snapshot.sound_inputs[0].app, "Meeting");
        assert_eq!(snapshot.cameras[0].is_in_use, Some(true));
    }

    #[test]
    fn a_window_defaults_to_solid_and_ordinary() {
        let window: WindowFact = serde_json::from_str(r#"{"app": "Editor", "width": 800, "height": 600}"#).unwrap();
        assert_eq!(window.alpha, 1.0);
        assert!(window.is_normal_level && !window.is_hidden_from_capture);
    }

    #[test]
    fn a_misspelt_field_is_refused_rather_than_read_as_nothing_seen() {
        assert!(
            serde_json::from_str::<SecondSnapshot>(r#"{"isNetworkVisible": true, "focussedApp": "Editor"}"#).is_err()
        );
        assert!(serde_json::from_str::<WindowFact>(r#"{"app": "Editor", "isHiddenFromCapture ": true}"#).is_err());
    }
}
