// SPDX-License-Identifier: AGPL-3.0-only

//! The scenario format and the machine that plays it back.

use adapter_replay::{ReplayMachine, Scenario};
use sapiens_domain::{EndedBy, EvidenceJudge, InputCounts, Invitation, Policy, Report, SessionReport, Signature};
use sapiens_ports::driven::{FocusSource, InputSource, NetworkFeed, ProcessSource, WindowSource};

const TWO_STEPS: &str = r#"{
  "name": "two-steps",
  "description": "A hidden overlay for two seconds, then nothing.",
  "origins": {"Helper": {"signature": "unsigned"}},
  "steps": [
    {"repeat": 12, "snapshot": {"windows": [{"app": "Helper", "width": 300, "height": 200, "isHiddenFromCapture": true}],
                               "focusedApp": "Editor", "input": {"keys": 3},
                               "connections": {"Helper": {"count": 1, "hosts": ["api.openai.com"]}}}},
    {"snapshot": {"isNetworkVisible": false}}
  ],
  "expect": {"apps": [{"app": "Helper", "ai": "hiddenAssistant",
                       "evidenceContains": [{"seen": "Contacted listed AI services", "measure": "OpenAI"}]}],
             "notCovered": ["Network connections"],
             "report": {"secondsCovered": 13, "apps": [{"app": "Helper", "isWithinPolicy": false}]}}
}"#;

fn scenario() -> Scenario {
    Scenario::from_json(TWO_STEPS).unwrap()
}

#[test]
fn repeats_and_loops_expand_into_one_frame_per_second() {
    let mut scenario = scenario();
    assert_eq!(scenario.frames().len(), 13);
    scenario.loops = 4;
    assert_eq!(scenario.frames().len(), 52);
}

#[test]
fn unknown_fields_are_rejected_so_a_typo_cannot_weaken_a_scenario() {
    let typo = TWO_STEPS.replace("\"expect\"", "\"expects\"");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"ai\":", "\"ia\":");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"measure\":", "\"measured\":");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"secondsCovered\":", "\"seconds\":");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"steps\":", "\"session\": {\"start\": {}}, \"steps\":");
    assert!(Scenario::from_json(&typo).is_err());
}

#[test]
fn apps_the_scenario_does_not_mention_are_ordinary_signed_apps() {
    let scenario = scenario();
    assert_eq!(scenario.origin_of("Editor").signature, Signature::Developer);
    assert_eq!(scenario.origin_of("Helper").signature, Signature::Unsigned);
}

#[test]
fn the_machine_shows_one_second_at_a_time_and_then_ends() {
    let mut machine = ReplayMachine::new(scenario());
    assert_eq!(machine.on_screen(), [], "nothing is shown before the first second");
    assert!(machine.advance());
    let windows = machine.on_screen();
    assert_eq!(windows.len(), 1);
    assert_eq!(machine.app_of(windows[0].pid).as_deref(), Some("Helper"));
    for _ in 0..12 {
        assert!(machine.advance());
    }
    assert_eq!(machine.on_screen(), [], "the last second has no windows");
    assert!(!machine.is_receiving());
    assert!(!machine.advance(), "the scenario is over");
}

#[test]
fn each_app_keeps_one_process_id_across_ports_and_clones() {
    let mut windows = ReplayMachine::new(scenario());
    let mut focus = windows.clone();
    let mut processes = windows.clone();
    windows.advance();
    let helper = windows.on_screen()[0].pid;
    let editor = focus.focused_pid().unwrap();
    assert_ne!(helper, editor);
    assert_eq!(processes.app_of(helper).as_deref(), Some("Helper"));
    assert_eq!(processes.app_of(editor).as_deref(), Some("Editor"));
    assert_eq!(processes.app_of(99), None);
    assert_eq!(processes.app_of(0), None);
}

#[test]
fn input_totals_grow_by_each_seconds_counts_from_wherever_they_started() {
    let mut machine = ReplayMachine::new(scenario()).with_counters_starting_at(1_000_000);
    let before = machine.counters();
    machine.advance();
    assert_eq!(machine.counters().since(&before), InputCounts { keys: 3, clicks: 0, scrolls: 0 });
}

#[test]
fn a_seconds_connections_are_handed_out_once() {
    let mut machine = ReplayMachine::new(scenario());
    machine.advance();
    assert_eq!(machine.drain().len(), 1);
    assert!(machine.drain().is_empty());
    machine.advance();
    assert_eq!(machine.drain().len(), 1);
}

#[test]
fn check_reports_every_mismatch_in_words() {
    let scenario = scenario();
    let failures = scenario.check(&Report::default());
    assert_eq!(failures.len(), 2, "{failures:?}");
    assert!(failures.iter().any(|line| line.contains("Helper") && line.contains("missing")));
    assert!(failures.iter().any(|line| line.contains("expected not covered: [\"Network connections\"]")));
}

fn judged(scenario: &Scenario) -> EvidenceJudge {
    let mut judge = EvidenceJudge::new();
    for frame in scenario.frames() {
        let report = judge.observe(&frame.snapshot, &frame.context);
        judge.learn(report.wants_origin.into_iter().map(|app| (app.clone(), scenario.origin_of(&app))));
    }
    judge
}

#[test]
fn a_scenario_that_states_no_session_is_a_rehearsal_with_no_invitation_that_ends_on_schedule() {
    let scenario = scenario();
    assert!(scenario.opening.is_rehearsal());
    assert_eq!(scenario.opening.invitation(), None);
    assert_eq!(scenario.closing.ended_by, EndedBy::Schedule);
}

#[test]
fn a_scenario_can_state_how_its_session_begins_and_is_concluded() {
    let session = r#""session": {
        "begin": {"invitation": {"version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind",
                                 "interviewer": "Dana Okafor", "title": "Senior engineer interview",
                                 "startsAt": "2026-12-04T10:00:00Z", "minutes": 45, "policy": "allowed",
                                 "level": "standard"},
                  "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false},
        "conclude": {"endedAt": "2026-12-04T10:20:00Z", "endedBy": "candidate"}},
      "steps":"#;
    let scenario = Scenario::from_json(&TWO_STEPS.replace("\"steps\":", session)).unwrap();
    assert!(!scenario.opening.is_rehearsal());
    assert_eq!(scenario.opening.invitation().map(Invitation::policy), Some(Policy::Allowed));
    assert_eq!(scenario.closing.ended_by, EndedBy::Candidate);

    let refused = TWO_STEPS.replace("\"steps\":", &session.replace("\"minutes\": 45", "\"minutes\": 2"));
    assert!(Scenario::from_json(&refused).unwrap_err().contains("minutes must be 5 to 480"));
}

#[test]
fn check_concluded_passes_a_report_that_meets_the_expectations() {
    let scenario = scenario();
    let report = SessionReport::of(
        &scenario.opening,
        scenario.closing.clone(),
        judged(&scenario).evidence_over_the_session().unwrap(),
    );
    assert_eq!(scenario.check_concluded(&report), Vec::<String>::new());
}

#[test]
fn check_concluded_reports_every_mismatch_in_words() {
    let stricter = TWO_STEPS.replace(
        r#""report": {"secondsCovered": 13, "apps": [{"app": "Helper", "isWithinPolicy": false}]}"#,
        r#""report": {"secondsCovered": 14, "hasInvitation": true, "isRehearsal": false, "endedBy": "candidate",
                      "notCovered": [], "timeline": [],
                      "apps": [{"app": "Helper", "isWithinPolicy": true, "microphoneSeconds": 5},
                               {"app": "Editor", "isWithinPolicy": false}, {"app": "Nowhere"}]}"#,
    );
    let scenario = Scenario::from_json(&stricter).unwrap();
    let report = SessionReport::of(
        &scenario.opening,
        scenario.closing.clone(),
        judged(&scenario).evidence_over_the_session().unwrap(),
    );
    let failures = scenario.check_concluded(&report);
    let expected = [
        "report: expected an invitation: true, found false",
        "report: expected a rehearsal: false, found true",
        "report: expected ended by Candidate, found Schedule",
        "report: expected seconds covered: 14, found 13",
        "report: expected not covered: [], found [\"Network connections\"]",
        "report: expected the timeline [], found [FocusStretch { app: \"Editor\", from_second: 0, to_second: 12 }]",
        "report: Helper: expected within policy true, found false",
        "report: Helper: expected 5 microphone seconds, found 0",
        "report: Editor: expected a finding, found none",
        "report: Nowhere is missing",
    ];
    assert_eq!(failures, expected);
}
