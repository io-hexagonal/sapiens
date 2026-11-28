// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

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
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct SecondSnapshot {
    pub cpu_by_app: BTreeMap<String, f64>,
    pub windows: Vec<WindowFact>,
    pub off_screen_hidden_apps: Vec<String>,
    pub focused_app: Option<String>,
    pub input: InputCounts,
    pub playing_apps: Vec<String>,
    pub recording_apps: Vec<String>,
    pub connections: BTreeMap<String, ConnectionBurst>,
    pub bundled_apps: Vec<String>,
    pub is_network_visible: bool,
}

impl Default for SecondSnapshot {
    fn default() -> Self {
        SecondSnapshot {
            cpu_by_app: BTreeMap::new(),
            windows: Vec::new(),
            off_screen_hidden_apps: Vec::new(),
            focused_app: None,
            input: InputCounts::default(),
            playing_apps: Vec::new(),
            recording_apps: Vec::new(),
            connections: BTreeMap::new(),
            bundled_apps: Vec::new(),
            is_network_visible: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct SessionContext {
    pub can_read_keyboard_focus: bool,
    pub display_count: u32,
    pub is_mirrored: bool,
    pub is_virtual_machine: bool,
}

impl Default for SessionContext {
    fn default() -> Self {
        SessionContext {
            can_read_keyboard_focus: true,
            display_count: 1,
            is_mirrored: false,
            is_virtual_machine: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_object_is_a_quiet_second_with_the_network_in_view() {
        let snapshot: SecondSnapshot = serde_json::from_str("{}").unwrap();
        assert_eq!(snapshot, SecondSnapshot::default());
        assert!(snapshot.is_network_visible);
    }

    #[test]
    fn a_window_defaults_to_solid_and_ordinary() {
        let window: WindowFact = serde_json::from_str(r#"{"app": "Editor", "width": 800, "height": 600}"#).unwrap();
        assert_eq!(window.alpha, 1.0);
        assert!(window.is_normal_level && !window.is_hidden_from_capture);
    }

    #[test]
    fn a_misspelt_field_is_refused_rather_than_read_as_nothing_seen() {
        assert!(serde_json::from_str::<SecondSnapshot>(r#"{"focussedApp": "Editor"}"#).is_err());
        assert!(serde_json::from_str::<WindowFact>(r#"{"app": "Editor", "isHiddenFromCapture ": true}"#).is_err());
        assert!(serde_json::from_str::<SessionContext>(r#"{"displays": 2}"#).is_err());
    }

    #[test]
    fn a_default_context_has_nothing_out_of_view() {
        let context: SessionContext = serde_json::from_str("{}").unwrap();
        assert!(context.can_read_keyboard_focus);
        assert_eq!(context.display_count, 1);
    }
}
