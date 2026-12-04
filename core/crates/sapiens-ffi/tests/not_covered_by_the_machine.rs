// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use common::{reply_read_then_freed, value};

use sapiens_ffi::c_interface::{not_covered_by_the_machine_json, not_covered_by_the_machine_raw};

const A_SECOND_DISPLAY_AND_NO_PERMISSIONS: &str = r#"{"environment": {"canReadKeyboardFocus": false, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": false, "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 2, "isMirrored": false, "isVirtualMachine": false}}"#;

#[test]
fn the_json_call_answers_with_what_the_machine_leaves_uncovered_in_the_cores_words() {
    assert_eq!(
        value(&not_covered_by_the_machine_json(A_SECOND_DISPLAY_AND_NO_PERMISSIONS)),
        serde_json::json!({"notCovered": [
            {"what": "A second display", "detail": "Connected. What it shows cannot be known."}
        ]})
    );
}

#[test]
fn the_json_call_lists_the_sound_inputs_and_cameras_a_machine_cannot_read() {
    let unreadable = A_SECOND_DISPLAY_AND_NO_PERMISSIONS
        .replace(r#""canReadSoundInputs": true"#, r#""canReadSoundInputs": false"#)
        .replace(r#""canReadCameras": true"#, r#""canReadCameras": false"#);
    let reply = value(&not_covered_by_the_machine_json(&unreadable));
    let what: Vec<&str> =
        reply["notCovered"].as_array().unwrap().iter().map(|spot| spot["what"].as_str().unwrap()).collect();
    assert_eq!(what, ["Which microphone each app used", "Cameras", "A second display"]);
}

#[test]
fn the_json_call_refuses_an_environment_that_leaves_out_a_fact() {
    let reply = value(&not_covered_by_the_machine_json(
        r#"{"environment": {"canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": true, "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 1, "isMirrored": false}}"#,
    ));
    let error = reply["error"].as_str().unwrap();
    assert!(error.contains("the machine request is not valid") && error.contains("isVirtualMachine"), "{error}");
}

#[test]
fn the_raw_call_reads_the_machine_and_answers_bad_pointers_and_bytes_with_an_error() {
    let request = A_SECOND_DISPLAY_AND_NO_PERMISSIONS;
    let not_utf8 = [0xff_u8, 0xfe];
    unsafe {
        let reply = reply_read_then_freed(not_covered_by_the_machine_raw(request.as_ptr(), request.len()));
        assert_eq!(reply["notCovered"][0]["what"], "A second display");
        assert!(reply_read_then_freed(not_covered_by_the_machine_raw(std::ptr::null(), 0))["error"].is_string());
        assert!(reply_read_then_freed(not_covered_by_the_machine_raw(not_utf8.as_ptr(), not_utf8.len()))["error"]
            .is_string());
    }
}
