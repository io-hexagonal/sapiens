// SPDX-License-Identifier: AGPL-3.0-only

//! The JSON protocol and the pointer handling, against a session that only records what it was asked.

use std::ffi::CStr;

use sapiens_domain::{Provenance, Report, SecondSnapshot, SessionContext, Signature};
use sapiens_ffi::{free_session, free_string, into_raw, learn_json, learn_raw, observe_json, observe_raw, reset_raw};
use sapiens_ports::driving::EvidenceSession;

#[derive(Default)]
struct Recorder {
    observed: Vec<(SecondSnapshot, SessionContext)>,
    learned: Vec<(String, Provenance)>,
    resets: u32,
    panic_on_observe: bool,
}

impl EvidenceSession for Recorder {
    fn reset(&mut self) {
        self.resets += 1;
        self.panic_on_observe = false;
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report {
        assert!(!self.panic_on_observe, "told to fail");
        self.observed.push((snapshot.clone(), context.clone()));
        Report { notes: vec![format!("seen {}", self.observed.len())], ..Report::default() }
    }

    fn learn(&mut self, origins: Vec<(String, Provenance)>) -> Report {
        self.learned.extend(origins);
        Report { wants_origin: vec![], ..Report::default() }
    }
}

fn value(json: &str) -> serde_json::Value {
    serde_json::from_str(json).expect("the reply is JSON")
}

#[test]
fn observe_decodes_the_snapshot_and_wraps_the_report() {
    let mut session = Recorder::default();
    let reply = observe_json(
        &mut session,
        r#"{"snapshot": {"focusedApp": "Editor", "input": {"keys": 4}}, "context": {"displayCount": 2}}"#,
    );
    assert_eq!(value(&reply)["report"]["notes"][0], "seen 1");
    assert_eq!(session.observed[0].0.focused_app.as_deref(), Some("Editor"));
    assert_eq!(session.observed[0].0.input.keys, 4);
    assert_eq!(session.observed[0].1.display_count, 2);
}

#[test]
fn observe_uses_a_default_context_when_none_is_sent() {
    let mut session = Recorder::default();
    observe_json(&mut session, r#"{"snapshot": {}}"#);
    assert_eq!(session.observed[0].1, SessionContext::default());
}

#[test]
fn a_misspelt_top_level_field_is_an_error_not_a_silent_default() {
    let mut session = Recorder::default();
    let reply = observe_json(&mut session, r#"{"snapshots": {}}"#);
    assert!(value(&reply)["error"].as_str().unwrap().contains("not valid"));
    assert_eq!(session.observed.len(), 0);
}

#[test]
fn invalid_json_is_an_error_reply() {
    let mut session = Recorder::default();
    assert!(value(&observe_json(&mut session, "{"))["error"].is_string());
    assert!(value(&learn_json(&mut session, "[]"))["error"].is_string());
}

#[test]
fn learn_decodes_origins_by_app_name() {
    let mut session = Recorder::default();
    let reply =
        learn_json(&mut session, r#"{"origins": {"agent": {"signature": "developer", "launcher": "Terminal"}}}"#);
    assert!(value(&reply)["report"].is_object());
    assert_eq!(session.learned[0].0, "agent");
    assert_eq!(session.learned[0].1.launcher.as_deref(), Some("Terminal"));
    assert_eq!(session.learned[0].1.signature, Signature::Developer);
}

#[test]
fn a_misspelt_origin_field_is_an_error_not_an_unknown_origin() {
    let mut session = Recorder::default();
    let reply = learn_json(&mut session, r#"{"origins": {"agent": {"launchedBy": "Terminal"}}}"#);
    assert!(value(&reply)["error"].as_str().unwrap().contains("launchedBy"));
    assert_eq!(session.learned.len(), 0);
}

/// Calls a raw function and takes ownership of the reply.
fn reply(pointer: *mut std::ffi::c_char) -> serde_json::Value {
    assert!(!pointer.is_null(), "a reply is always returned");
    // SAFETY: the pointer was just returned by the library and is freed once, here.
    let text = unsafe { CStr::from_ptr(pointer) }.to_str().unwrap().to_owned();
    unsafe { free_string(pointer) };
    value(&text)
}

#[test]
fn the_raw_calls_round_trip_through_pointers() {
    let handle = into_raw(Box::new(Recorder::default()));
    let request = br#"{"snapshot": {}}"#;
    // SAFETY: `handle` is live and `request` is a valid slice.
    unsafe {
        assert_eq!(reply(observe_raw(handle, request.as_ptr(), request.len()))["report"]["notes"][0], "seen 1");
        assert_eq!(reply(observe_raw(handle, request.as_ptr(), request.len()))["report"]["notes"][0], "seen 2");
        let origins = br#"{"origins": {}}"#;
        assert!(reply(learn_raw(handle, origins.as_ptr(), origins.len()))["report"].is_object());
        free_session(handle);
    }
}

#[test]
fn null_pointers_and_bad_bytes_are_error_replies_not_crashes() {
    let handle = into_raw(Box::new(Recorder::default()));
    let request = b"{}";
    let not_utf8 = [0xff_u8, 0xfe];
    // SAFETY: null pointers are documented as accepted; the others are valid.
    unsafe {
        assert!(reply(observe_raw(std::ptr::null_mut(), request.as_ptr(), request.len()))["error"].is_string());
        assert!(reply(observe_raw(handle, std::ptr::null(), 0))["error"].is_string());
        assert!(reply(observe_raw(handle, not_utf8.as_ptr(), not_utf8.len()))["error"].is_string());
        reset_raw(std::ptr::null_mut());
        free_session(std::ptr::null_mut());
        free_string(std::ptr::null_mut());
        free_session(handle);
    }
}

#[test]
fn a_panic_inside_the_rules_becomes_an_error_and_the_session_stays_closed_until_reset() {
    let handle = into_raw(Box::new(Recorder { panic_on_observe: true, ..Recorder::default() }));
    let request = br#"{"snapshot": {}}"#;
    // SAFETY: `handle` is live and `request` is a valid slice.
    unsafe {
        assert!(reply(observe_raw(handle, request.as_ptr(), request.len()))["error"]
            .as_str()
            .unwrap()
            .contains("reset"));
        let origins = br#"{"origins": {}}"#;
        assert!(reply(learn_raw(handle, origins.as_ptr(), origins.len()))["error"].is_string(), "stays closed");
        reset_raw(handle);
        assert!(reply(observe_raw(handle, request.as_ptr(), request.len()))["report"].is_object(), "open again");
        free_session(handle);
    }
}
