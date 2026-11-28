// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::CStr;

use sapiens_domain::{
    BlindSpot, ConcludeRefusal, EndedBy, Policy, Provenance, Report, SecondSnapshot, SessionClosing, SessionContext,
    SessionOpening, SessionReport, Signature,
};
use sapiens_ffi::{
    begin_json, begin_raw, conclude_json, conclude_raw, free_session, free_string, into_raw, learn_json, learn_raw,
    observe_json, observe_raw, reset_raw,
};
use sapiens_ports::driving::EvidenceSession;

#[derive(Default)]
struct Recorder {
    observed: Vec<(SecondSnapshot, SessionContext)>,
    learned: Vec<(String, Provenance)>,
    begun: Vec<SessionOpening>,
    concluded: Vec<SessionClosing>,
    resets: u32,
    panic_on_observe: bool,
}

impl EvidenceSession for Recorder {
    fn reset(&mut self) {
        self.resets += 1;
        self.panic_on_observe = false;
    }

    fn begin(&mut self, opening: SessionOpening) {
        self.begun.push(opening);
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report {
        assert!(!self.panic_on_observe, "told to fail");
        self.observed.push((snapshot.clone(), context.clone()));
        let seen = BlindSpot { what: format!("seen {}", self.observed.len()), detail: String::new() };
        Report { not_covered: vec![seen], ..Report::default() }
    }

    fn learn(&mut self, origins: Vec<(String, Provenance)>) -> Report {
        self.learned.extend(origins);
        Report { wants_origin: vec![], ..Report::default() }
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        if self.begun.is_empty() {
            return Err(ConcludeRefusal::NotBegun);
        }
        self.concluded.push(closing);
        Ok(serde_json::from_str(REPORT_OF_AN_EMPTY_REHEARSAL).unwrap())
    }
}

const INVITATION: &str = r#"{"version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind",
    "interviewer": "Dana Okafor", "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z",
    "minutes": 45, "policy": "allowedIfDisclosed", "level": "full"}"#;

const REPORT_OF_AN_EMPTY_REHEARSAL: &str = r#"{"version": 1, "invitation": null,
    "session": {"startedAt": "2026-12-03T18:00:00Z", "endedAt": "2026-12-03T18:10:00Z", "endedBy": "candidate",
                "isRehearsal": true, "secondsCovered": 0},
    "notCovered": [], "apps": [], "timeline": []}"#;

const CONCLUDE: &str = r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule"}"#;

fn begin_under_the_invitation() -> String {
    format!(r#"{{"invitation": {INVITATION}, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false}}"#)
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
    assert_eq!(value(&reply)["report"]["notCovered"][0]["what"], "seen 1");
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

#[test]
fn begin_decodes_the_invitation_and_the_start_and_answers_with_the_session_it_began() {
    let mut session = Recorder::default();
    let reply = value(&begin_json(&mut session, &begin_under_the_invitation()));
    assert_eq!(reply["session"]["startedAt"], "2026-12-04T10:02:11Z");
    assert_eq!(reply["session"]["isRehearsal"], false);
    assert_eq!(reply["session"]["invitation"], value(INVITATION));
    let begun = &session.begun[0];
    assert_eq!(begun.invitation().unwrap().policy(), Policy::AllowedIfDisclosed);
    assert_eq!(begun.started_at().as_str(), "2026-12-04T10:02:11Z");
    assert!(!begun.is_rehearsal());
}

#[test]
fn begin_accepts_a_rehearsal_with_no_invitation() {
    let mut session = Recorder::default();
    let reply =
        begin_json(&mut session, r#"{"invitation": null, "startedAt": "2026-12-03T18:00:00Z", "isRehearsal": true}"#);
    assert_eq!(value(&reply)["session"]["invitation"], serde_json::Value::Null);
    assert!(session.begun[0].is_rehearsal());
}

#[test]
fn begin_refuses_what_the_format_does_not_allow_and_begins_nothing() {
    let refused = [
        (
            r#"{"invitation": null, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false}"#.to_string(),
            "needs an invitation",
        ),
        (begin_under_the_invitation().replace("\"version\": 1", "\"version\": 2"), "version 2 is not known"),
        (begin_under_the_invitation().replace("\"minutes\": 45", "\"minutes\": 481"), "minutes must be 5 to 480"),
        (begin_under_the_invitation().replace("\"level\"", "\"depth\""), "depth"),
        (begin_under_the_invitation().replace("\"isRehearsal\"", "\"rehearsal\""), "rehearsal"),
        (begin_under_the_invitation().replace("10:02:11Z", "10:02:11"), "not a time in UTC"),
        ("{}".to_string(), "missing field"),
    ];
    let mut session = Recorder::default();
    for (request, reason) in refused {
        let reply = value(&begin_json(&mut session, &request));
        let said = reply["error"].as_str().unwrap_or_else(|| panic!("{request} was accepted"));
        assert!(said.contains("the begin request is not valid") && said.contains(reason), "{said}");
    }
    assert_eq!(session.begun.len(), 0);
}

#[test]
fn conclude_decodes_the_end_and_wraps_the_session_report() {
    let mut session = Recorder::default();
    begin_json(&mut session, &begin_under_the_invitation());
    let reply = value(&conclude_json(&mut session, CONCLUDE));
    assert_eq!(reply["sessionReport"], value(REPORT_OF_AN_EMPTY_REHEARSAL));
    assert_eq!(session.concluded[0].ended_at.as_str(), "2026-12-04T10:45:00Z");
    assert_eq!(session.concluded[0].ended_by, EndedBy::Schedule);
}

#[test]
fn a_session_that_refuses_to_conclude_is_an_error_reply_that_says_why() {
    let mut session = Recorder::default();
    let reply = value(&conclude_json(&mut session, CONCLUDE));
    assert!(reply["error"].as_str().unwrap().contains("no session was begun"), "{reply}");
}

#[test]
fn conclude_refuses_a_request_the_format_does_not_allow() {
    let mut session = Recorder::default();
    begin_json(&mut session, &begin_under_the_invitation());
    for request in [
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "interviewer"}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z"}"#,
        r#"{"endedAt": "10:45", "endedBy": "schedule"}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", "sendTo": "x"}"#,
    ] {
        let reply = value(&conclude_json(&mut session, request));
        assert!(reply["error"].as_str().unwrap().contains("the conclude request is not valid"), "{request}");
    }
    assert_eq!(session.concluded.len(), 0);
}

fn reply_read_then_freed(pointer: *mut std::ffi::c_char) -> serde_json::Value {
    assert!(!pointer.is_null(), "a reply is always returned");
    let text = unsafe { CStr::from_ptr(pointer) }.to_str().unwrap().to_owned();
    unsafe { free_string(pointer) };
    value(&text)
}

#[test]
fn the_raw_calls_round_trip_through_pointers() {
    let handle = into_raw(Box::new(Recorder::default()));
    let request = br#"{"snapshot": {}}"#;
    unsafe {
        assert_eq!(
            reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["report"]["notCovered"][0]
                ["what"],
            "seen 1"
        );
        assert_eq!(
            reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["report"]["notCovered"][0]
                ["what"],
            "seen 2"
        );
        let origins = br#"{"origins": {}}"#;
        assert!(reply_read_then_freed(learn_raw(handle, origins.as_ptr(), origins.len()))["report"].is_object());
        free_session(handle);
    }
}

#[test]
fn null_pointers_and_bad_bytes_are_error_replies_not_crashes() {
    let handle = into_raw(Box::new(Recorder::default()));
    let request = b"{}";
    let not_utf8 = [0xff_u8, 0xfe];
    unsafe {
        assert!(reply_read_then_freed(observe_raw(std::ptr::null_mut(), request.as_ptr(), request.len()))["error"]
            .is_string());
        assert!(reply_read_then_freed(observe_raw(handle, std::ptr::null(), 0))["error"].is_string());
        assert!(reply_read_then_freed(observe_raw(handle, not_utf8.as_ptr(), not_utf8.len()))["error"].is_string());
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
    unsafe {
        assert!(reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["error"]
            .as_str()
            .unwrap()
            .contains("reset"));
        let origins = br#"{"origins": {}}"#;
        assert!(
            reply_read_then_freed(learn_raw(handle, origins.as_ptr(), origins.len()))["error"].is_string(),
            "stays closed"
        );
        reset_raw(handle);
        assert!(
            reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["report"].is_object(),
            "open again"
        );
        free_session(handle);
    }
}

#[test]
fn a_session_is_begun_and_concluded_through_pointers() {
    let handle = into_raw(Box::new(Recorder::default()));
    let begin = begin_under_the_invitation();
    unsafe {
        assert!(
            reply_read_then_freed(conclude_raw(handle, CONCLUDE.as_ptr(), CONCLUDE.len()))["error"].is_string(),
            "not begun"
        );
        assert_eq!(
            reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["session"]["isRehearsal"],
            false
        );
        assert!(
            reply_read_then_freed(conclude_raw(handle, CONCLUDE.as_ptr(), CONCLUDE.len()))["sessionReport"].is_object()
        );
        free_session(handle);
    }
}

#[test]
fn null_pointers_to_begin_and_conclude_are_error_replies_not_crashes() {
    let handle = into_raw(Box::new(Recorder::default()));
    unsafe {
        assert!(reply_read_then_freed(begin_raw(std::ptr::null_mut(), CONCLUDE.as_ptr(), CONCLUDE.len()))["error"]
            .is_string());
        assert!(reply_read_then_freed(begin_raw(handle, std::ptr::null(), 0))["error"].is_string());
        assert!(reply_read_then_freed(conclude_raw(std::ptr::null_mut(), CONCLUDE.as_ptr(), CONCLUDE.len()))["error"]
            .is_string());
        assert!(reply_read_then_freed(conclude_raw(handle, std::ptr::null(), 0))["error"].is_string());
        free_session(handle);
    }
}

#[test]
fn a_session_closed_by_a_failure_refuses_to_begin_or_conclude_until_reset() {
    let handle = into_raw(Box::new(Recorder { panic_on_observe: true, ..Recorder::default() }));
    let observe = br#"{"snapshot": {}}"#;
    let begin = begin_under_the_invitation();
    unsafe {
        assert!(reply_read_then_freed(observe_raw(handle, observe.as_ptr(), observe.len()))["error"].is_string());
        assert!(reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["error"]
            .as_str()
            .unwrap()
            .contains("reset"));
        assert!(reply_read_then_freed(conclude_raw(handle, CONCLUDE.as_ptr(), CONCLUDE.len()))["error"].is_string());
        reset_raw(handle);
        assert!(
            reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["session"].is_object(),
            "open again"
        );
        free_session(handle);
    }
}
