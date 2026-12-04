// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use common::{reply_read_then_freed, value};

use sapiens_domain::{
    BlindSpot, ConcludeRefusal, EndedBy, Environment, EvidenceThisSecond, Origin, Policy, SecondSnapshot,
    SessionClosing, SessionOpening, SessionReport, Signature,
};
use sapiens_ffi::c_interface::{
    begin_json, begin_raw, conclude_json, conclude_raw, free_session_raw, free_string_raw, into_raw, learn_json,
    learn_raw, observe_json, observe_raw, report_writer_json, report_writer_raw, restart_rules_raw,
};
use sapiens_ports::driving::EvidenceSession;

#[derive(Default)]
struct Recorder {
    observed: Vec<(SecondSnapshot, Environment)>,
    learned: Vec<(String, Origin)>,
    begun: Vec<SessionOpening>,
    concluded: Vec<SessionClosing>,
    restarts_of_the_rules: u32,
    panics_on_observe: bool,
}

impl EvidenceSession for Recorder {
    fn begin(&mut self, opening: SessionOpening) {
        self.begun.push(opening);
    }

    fn restart_rules(&mut self) {
        self.restarts_of_the_rules += 1;
        self.panics_on_observe = false;
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        assert!(!self.panics_on_observe, "told to fail");
        self.observed.push((snapshot.clone(), environment.clone()));
        let seen = BlindSpot { what: format!("seen {}", self.observed.len()), detail: String::new() };
        EvidenceThisSecond { not_covered: vec![seen], ..EvidenceThisSecond::default() }
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        self.learned.extend(origins);
        EvidenceThisSecond { origins_wanted: vec![], ..EvidenceThisSecond::default() }
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        if self.begun.is_empty() {
            return Err(ConcludeRefusal::NotBegun);
        }
        self.concluded.push(closing);
        Ok(serde_json::from_str(REPORT_OF_AN_EMPTY_REHEARSAL).unwrap())
    }
}

fn invitation() -> String {
    include_str!("../../../fixtures/formats/invitation.json")
        .replace("\"notAllowed\"", "\"allowedIfDisclosed\"")
        .replace("\"standard\"", "\"full\"")
}

const REPORT_OF_AN_EMPTY_REHEARSAL: &str = r#"{"version": 1, "invitation": null,
    "session": {"startedAt": "2026-12-03T18:00:00Z", "endedAt": "2026-12-03T18:10:00Z", "endedBy": "candidate",
                "isRehearsal": true, "secondsCovered": 0},
    "writtenBy": {"version": "0.1", "build": "1"},
    "notCovered": [], "apps": [], "partsOfTheOperatingSystemLeftOut": 0, "timeline": []}"#;

const A_QUIET_SECOND: &str = r#"{"snapshot": {"isNetworkVisible": true},
    "environment": {"canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": true, "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 1,
                    "isMirrored": false, "isVirtualMachine": false}}"#;

const CONCLUDE: &str =
    r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", "writtenBy": {"version": "0.1", "build": "1"}}"#;

fn begin_under_the_invitation() -> String {
    format!(r#"{{"invitation": {}, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false}}"#, invitation())
}

#[test]
fn observe_decodes_the_snapshot_and_wraps_the_evidence_of_this_second() {
    let mut session = Recorder::default();
    let reply = observe_json(
        &mut session,
        r#"{"snapshot": {"focusedApp": "Editor", "input": {"keys": 4}, "isNetworkVisible": false},
            "environment": {"canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": false,
                            "canReadSoundInputs": true, "canReadCameras": true,
                            "displayCount": 2, "isMirrored": false, "isVirtualMachine": false}}"#,
    );
    assert_eq!(value(&reply)["evidenceThisSecond"]["notCovered"][0]["what"], "seen 1");
    assert!(!session.observed[0].0.is_network_visible);
    assert_eq!(session.observed[0].0.focused_app.as_deref(), Some("Editor"));
    assert_eq!(session.observed[0].0.input.keys, 4);
    assert_eq!(session.observed[0].1.display_count, 2);
    assert!(!session.observed[0].1.can_read_whether_windows_hide_from_capture);
}

#[test]
fn observe_refuses_a_request_that_leaves_out_a_coverage_fact_and_observes_nothing() {
    let mut session = Recorder::default();
    let stated = value(A_QUIET_SECOND);
    let coverage_facts = [
        "/snapshot/isNetworkVisible",
        "/environment",
        "/environment/canReadKeyboardFocus",
        "/environment/canCountInput",
        "/environment/canReadWhetherWindowsHideFromCapture",
        "/environment/canReadSoundInputs",
        "/environment/canReadCameras",
        "/environment/displayCount",
        "/environment/isMirrored",
        "/environment/isVirtualMachine",
    ];
    for fact in coverage_facts {
        let (holder, field) = fact.rsplit_once('/').unwrap();
        let mut without_it = stated.clone();
        without_it.pointer_mut(holder).unwrap().as_object_mut().unwrap().remove(field);
        let reply = value(&observe_json(&mut session, &without_it.to_string()));
        let said = reply["error"].as_str().unwrap_or_else(|| panic!("a request without {fact} was accepted"));
        assert!(said.contains("the observe request is not valid") && said.contains(field), "{said}");
    }
    assert_eq!(session.observed.len(), 0);

    observe_json(&mut session, A_QUIET_SECOND);
    assert_eq!(session.observed[0].0, SecondSnapshot::quiet_with_the_network_in_view());
    assert_eq!(session.observed[0].1, Environment::with_nothing_out_of_view());
}

#[test]
fn a_misspelt_top_level_field_is_an_error_not_a_silent_default() {
    let mut session = Recorder::default();
    let reply = observe_json(&mut session, r#"{"snapshots": {}}"#);
    assert!(value(&reply)["error"].as_str().unwrap().contains("not valid"));
    assert!(value(&reply).get("rulesMustRestart").is_none(), "a refused request needs no restart of the rules");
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
    learn_json(&mut session, r#"{"origins": {"BiomeAgent": {"isPartOfTheOperatingSystem": true}}}"#);
    assert!(value(&reply)["evidenceThisSecond"].is_object());
    assert_eq!(session.learned[0].0, "agent");
    assert_eq!(session.learned[0].1.launcher.as_deref(), Some("Terminal"));
    assert_eq!(session.learned[0].1.signature, Signature::Developer);
    assert!(!session.learned[0].1.is_part_of_the_operating_system);
    assert_eq!(session.learned[1].0, "BiomeAgent");
    assert!(session.learned[1].1.is_part_of_the_operating_system);
}

#[test]
fn a_misspelt_origin_field_is_an_error_not_an_unknown_origin() {
    let mut session = Recorder::default();
    let reply = learn_json(&mut session, r#"{"origins": {"agent": {"launchedBy": "Terminal"}}}"#);
    assert!(value(&reply)["error"].as_str().unwrap().contains("launchedBy"));
    assert_eq!(session.learned.len(), 0);
}

#[test]
fn begin_decodes_the_invitation_and_the_start_and_answers_with_the_opening_it_accepted() {
    let mut session = Recorder::default();
    let reply = value(&begin_json(&mut session, &begin_under_the_invitation()));
    assert_eq!(reply["opening"]["startedAt"], "2026-12-04T10:02:11Z");
    assert_eq!(reply["opening"]["isRehearsal"], false);
    assert_eq!(reply["opening"]["invitation"], value(&invitation()));
    assert_eq!(
        reply["secondsUntilItsMinutesRunOut"],
        45 * 60,
        "the invitation's 45 minutes, which only the core counts"
    );
    assert_eq!(
        reply["level"],
        value(&invitation())["level"],
        "the level the rules observe at, which is the invitation's"
    );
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
    assert_eq!(value(&reply)["opening"]["invitation"], serde_json::Value::Null);
    assert_eq!(value(&reply)["secondsUntilItsMinutesRunOut"], serde_json::Value::Null, "a rehearsal has no schedule");
    assert_eq!(value(&reply)["level"], "standard", "the level of a rehearsal with no invitation is the core's to say");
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
fn conclude_decodes_the_end_and_answers_with_the_session_report_itself_byte_for_byte() {
    let mut session = Recorder::default();
    begin_json(&mut session, &begin_under_the_invitation());
    let reply = conclude_json(&mut session, CONCLUDE);
    let report: SessionReport = serde_json::from_str(REPORT_OF_AN_EMPTY_REHEARSAL).unwrap();
    assert_eq!(reply, serde_json::to_string(&report).unwrap());
    assert_eq!(serde_json::from_str::<SessionReport>(&reply).unwrap(), report);
    assert_eq!(session.concluded[0].ended_at.as_str(), "2026-12-04T10:45:00Z");
    assert_eq!(session.concluded[0].ended_by, EndedBy::Schedule);
}

#[test]
fn a_session_that_refuses_to_conclude_is_an_error_reply_that_says_why() {
    let mut session = Recorder::default();
    let reply = conclude_json(&mut session, CONCLUDE);
    assert!(value(&reply)["error"].as_str().unwrap().contains("no session was begun"), "{reply}");
    assert!(serde_json::from_str::<SessionReport>(&reply).is_err(), "a refusal is never read as a report");
}

#[test]
fn conclude_refuses_a_request_the_format_does_not_allow() {
    let mut session = Recorder::default();
    begin_json(&mut session, &begin_under_the_invitation());
    for request in [
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "interviewer", "writtenBy": {"version": "0.1", "build": "1"}}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z", "writtenBy": {"version": "0.1", "build": "1"}}"#,
        r#"{"endedAt": "10:45", "endedBy": "schedule", "writtenBy": {"version": "0.1", "build": "1"}}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule"}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", "writtenBy": {"version": "0.1"}}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", "writtenBy": {"version": "0.1", "build": ""}}"#,
        r#"{"endedAt": "2026-12-04T10:45:00Z", "endedBy": "schedule", "writtenBy": {"version": "0.1", "build": "1"}, "sendTo": "x"}"#,
    ] {
        let reply = value(&conclude_json(&mut session, request));
        assert!(reply["error"].as_str().unwrap().contains("the conclude request is not valid"), "{request}");
    }
    assert_eq!(session.concluded.len(), 0);
}

#[test]
fn the_raw_calls_round_trip_through_pointers() {
    let handle = into_raw(Box::new(Recorder::default()));
    let request = A_QUIET_SECOND.as_bytes();
    unsafe {
        assert_eq!(
            reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["evidenceThisSecond"]
                ["notCovered"][0]["what"],
            "seen 1"
        );
        assert_eq!(
            reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["evidenceThisSecond"]
                ["notCovered"][0]["what"],
            "seen 2"
        );
        let origins = br#"{"origins": {}}"#;
        assert!(
            reply_read_then_freed(learn_raw(handle, origins.as_ptr(), origins.len()))["evidenceThisSecond"].is_object()
        );
        free_session_raw(handle);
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
        restart_rules_raw(std::ptr::null_mut());
        free_session_raw(std::ptr::null_mut());
        free_string_raw(std::ptr::null_mut());
        free_session_raw(handle);
    }
}

#[test]
fn a_panic_inside_the_rules_becomes_an_error_and_the_session_stays_closed_until_its_rules_are_restarted() {
    let handle = into_raw(Box::new(Recorder { panics_on_observe: true, ..Recorder::default() }));
    let request = A_QUIET_SECOND.as_bytes();
    unsafe {
        let failed = reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()));
        assert!(failed["error"].as_str().unwrap().contains("restart its rules"));
        assert_eq!(failed["rulesMustRestart"], true, "a host tells this refusal apart without reading its words");
        let origins = br#"{"origins": {}}"#;
        let closed = reply_read_then_freed(learn_raw(handle, origins.as_ptr(), origins.len()));
        assert!(closed["error"].is_string(), "stays closed");
        assert_eq!(closed["rulesMustRestart"], true);
        let refused = reply_read_then_freed(learn_raw(handle, std::ptr::null(), 0));
        assert_eq!(refused["rulesMustRestart"], true, "while closed, every call says so");
        restart_rules_raw(handle);
        assert!(
            reply_read_then_freed(observe_raw(handle, request.as_ptr(), request.len()))["evidenceThisSecond"]
                .is_object(),
            "open again"
        );
        free_session_raw(handle);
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
            reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["opening"]["isRehearsal"],
            false
        );
        assert_eq!(
            reply_read_then_freed(conclude_raw(handle, CONCLUDE.as_ptr(), CONCLUDE.len())),
            value(REPORT_OF_AN_EMPTY_REHEARSAL)
        );
        free_session_raw(handle);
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
        free_session_raw(handle);
    }
}

#[test]
fn a_session_closed_by_a_failure_refuses_to_begin_or_conclude_until_its_rules_are_restarted() {
    let handle = into_raw(Box::new(Recorder { panics_on_observe: true, ..Recorder::default() }));
    let observe = A_QUIET_SECOND.as_bytes();
    let begin = begin_under_the_invitation();
    unsafe {
        assert!(reply_read_then_freed(observe_raw(handle, observe.as_ptr(), observe.len()))["error"].is_string());
        assert!(reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["error"]
            .as_str()
            .unwrap()
            .contains("restart its rules"));
        assert!(reply_read_then_freed(conclude_raw(handle, CONCLUDE.as_ptr(), CONCLUDE.len()))["error"].is_string());
        restart_rules_raw(handle);
        assert!(
            reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["opening"].is_object(),
            "open again"
        );
        free_session_raw(handle);
    }
}

#[test]
fn restarting_the_rules_after_a_failure_opens_the_session_again_and_keeps_what_it_began_with() {
    let handle = into_raw(Box::new(Recorder { panics_on_observe: true, ..Recorder::default() }));
    let observe = A_QUIET_SECOND.as_bytes();
    let begin = begin_under_the_invitation();
    unsafe {
        assert!(reply_read_then_freed(begin_raw(handle, begin.as_ptr(), begin.len()))["opening"].is_object());
        assert!(reply_read_then_freed(observe_raw(handle, observe.as_ptr(), observe.len()))["error"]
            .as_str()
            .unwrap()
            .contains("restart its rules"));
        restart_rules_raw(handle);
        assert!(
            reply_read_then_freed(observe_raw(handle, observe.as_ptr(), observe.len()))["evidenceThisSecond"]
                .is_object(),
            "open again"
        );
        assert_eq!(
            reply_read_then_freed(conclude_raw(handle, CONCLUDE.as_ptr(), CONCLUDE.len())),
            value(REPORT_OF_AN_EMPTY_REHEARSAL),
            "still begun"
        );
        free_session_raw(handle);
    }
}

#[test]
fn the_report_writer_is_answered_as_accepted_or_refused_before_any_session_needs_it() {
    let accepted = value(&report_writer_json(r#"{"writtenBy": {"version": "0.1", "build": "6"}}"#));
    assert_eq!(accepted, serde_json::json!({"writtenBy": {"version": "0.1", "build": "6"}}));
    for refused in [
        r#"{"writtenBy": {"version": "1.0 RC", "build": "6"}}"#,
        r#"{"writtenBy": {"version": "0.1", "build": "6 (beta)"}}"#,
        r#"{"writtenBy": {"version": "0.1", "build": ""}}"#,
        r#"{"writtenBy": {"version": "0.1"}}"#,
        r#"{"version": "0.1", "build": "6"}"#,
    ] {
        let reply = value(&report_writer_json(refused));
        assert!(reply["error"].as_str().unwrap().contains("the report writer request is not valid"), "{refused}");
    }
    let request = r#"{"writtenBy": {"version": "0.1", "build": "6"}}"#;
    unsafe {
        assert_eq!(reply_read_then_freed(report_writer_raw(request.as_ptr(), request.len())), accepted);
        assert!(reply_read_then_freed(report_writer_raw(std::ptr::null(), 0))["error"].is_string());
    }
}
