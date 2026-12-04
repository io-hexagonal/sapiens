// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Environment {
    pub can_read_keyboard_focus: bool,
    pub can_count_input: bool,
    pub can_read_whether_windows_hide_from_capture: bool,
    pub can_read_sound_inputs: bool,
    pub can_read_cameras: bool,
    pub display_count: u32,
    pub is_mirrored: bool,
    pub is_virtual_machine: bool,
}

impl Environment {
    pub fn with_nothing_out_of_view() -> Self {
        Environment {
            can_read_keyboard_focus: true,
            can_count_input: true,
            can_read_whether_windows_hide_from_capture: true,
            can_read_sound_inputs: true,
            can_read_cameras: true,
            display_count: 1,
            is_mirrored: false,
            is_virtual_machine: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING_OUT_OF_VIEW: &str = r#"{"canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": true,
        "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 1, "isMirrored": false, "isVirtualMachine": false}"#;

    #[test]
    fn an_environment_that_leaves_out_any_coverage_fact_is_refused() {
        let stated: serde_json::Value = serde_json::from_str(NOTHING_OUT_OF_VIEW).unwrap();
        assert_eq!(
            serde_json::from_value::<Environment>(stated.clone()).unwrap(),
            Environment::with_nothing_out_of_view()
        );
        for fact in [
            "canReadKeyboardFocus",
            "canCountInput",
            "canReadWhetherWindowsHideFromCapture",
            "canReadSoundInputs",
            "canReadCameras",
            "displayCount",
            "isMirrored",
            "isVirtualMachine",
        ] {
            let mut without_it = stated.clone();
            without_it.as_object_mut().unwrap().remove(fact);
            let refusal = serde_json::from_value::<Environment>(without_it).unwrap_err();
            assert!(refusal.to_string().contains(fact), "{refusal}");
        }
    }

    #[test]
    fn a_misspelt_field_is_refused_rather_than_read_as_everything_in_view() {
        let misspelt = NOTHING_OUT_OF_VIEW.replace("displayCount", "displays");
        let refusal = serde_json::from_str::<Environment>(&misspelt).unwrap_err();
        assert!(refusal.to_string().contains("unknown field"), "{refusal}");
    }
}
