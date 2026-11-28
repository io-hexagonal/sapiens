// SPDX-License-Identifier: AGPL-3.0-only

//! What a host tells the judge.
//!
//! Every field has a default, so a host sends only what it saw. Unknown fields are refused
//! rather than ignored: a misspelt name would otherwise read as "nothing seen".

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One window, already attributed to an app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct WindowFact {
    pub app: String,
    pub width: f64,
    pub height: f64,
    /// 0 is fully transparent, 1 is solid.
    pub alpha: f64,
    /// An ordinary window, as opposed to a panel or overlay that floats above other apps.
    pub is_normal_level: bool,
    /// Excludes itself from screenshots and screen sharing.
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

/// How many input events happened in one second, across the whole system. Counts only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct InputCounts {
    pub keys: u32,
    pub clicks: u32,
    pub scrolls: u32,
}

/// New connections one app opened in one second.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ConnectionBurst {
    pub count: u32,
    /// The destinations that had a name or an address.
    pub hosts: Vec<String>,
}

/// Everything observed about the machine in one second. This is the only input the rules
/// take, so a test (or another operating system) only has to produce these.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct SecondSnapshot {
    /// Processor use per app, as a percentage of one core.
    pub cpu_by_app: BTreeMap<String, f64>,
    /// Windows on screen, front to back, without the system's own menu bar, dock or taskbar.
    pub windows: Vec<WindowFact>,
    /// One entry per window that hides from capture and is not on screen right now.
    pub off_screen_hidden_apps: Vec<String>,
    /// The app keys and clicks are going to, if one can be identified.
    pub focused_app: Option<String>,
    pub input: InputCounts,
    pub playing_apps: Vec<String>,
    pub recording_apps: Vec<String>,
    pub connections: BTreeMap<String, ConnectionBurst>,
    /// Apps that are packaged as apps, as opposed to bare programs.
    pub bundled_apps: Vec<String>,
    /// False when connections cannot be observed at all, which is different from "none seen".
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

/// What this machine keeps out of view, apart from the network (see
/// [`SecondSnapshot::is_network_visible`]).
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
