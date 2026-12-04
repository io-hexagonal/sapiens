// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use adapter_replay::{ReplayMachine, Scenario};
use sapiens_domain::{
    EndedBy, Environment, EvidenceJudge, EvidenceThisSecond, InputCounts, Invitation, Origin, Policy, SecondSnapshot,
    SessionClosing, SessionOpening, SessionReport, Signature,
};
use sapiens_ports::driven::{
    AudioSource, CameraSource, FocusSource, InputSource, NetworkFeed, WindowSource, WindowsThisSecond,
};

const TWO_STEPS: &str = r#"{
  "name": "two-steps",
  "description": "A hidden overlay for two seconds, then nothing.",
  "origins": {"Helper": {"signature": "unsigned"}},
  "steps": [
    {"repeat": 12, "snapshot": {"windows": [{"app": "Helper", "width": 300, "height": 200, "isHiddenFromCapture": true}],
                               "focusedApp": "Editor", "input": {"keys": 3},
                               "connections": {"Helper": {"count": 1, "destinations": ["api.openai.com"]}}}},
    {"snapshot": {"isNetworkVisible": false}}
  ],
  "expect": {"apps": [{"app": "Helper", "finding": "hiddenAssistant",
                       "evidenceContains": [{"seen": "Contacted listed AI services", "services": ["OpenAI"]}]}],
             "notCovered": ["Network connections"],
             "sessionReport": {"secondsCovered": 13, "apps": [{"app": "Helper", "hasFinding": false}]}}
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
    let typo = TWO_STEPS.replace("\"finding\":", "\"findings\":");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"services\":", "\"service\":");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"secondsCovered\":", "\"seconds\":");
    assert!(Scenario::from_json(&typo).is_err());
    let typo = TWO_STEPS.replace("\"steps\":", "\"session\": {\"start\": {}}, \"steps\":");
    assert!(Scenario::from_json(&typo).is_err());
}

#[test]
fn a_step_that_does_not_state_its_coverage_has_everything_in_view() {
    let frames = scenario().frames();
    assert!(frames[0].snapshot.is_network_visible);
    assert_eq!(frames[0].environment, Environment::with_nothing_out_of_view());
    assert!(!frames[12].snapshot.is_network_visible, "what a step states is kept");
}

#[test]
fn a_step_states_only_the_coverage_facts_that_differ() {
    let with_a_second_display =
        TWO_STEPS.replace(r#"{"snapshot": {"isNetworkVisible": false}}"#, r#"{"environment": {"displayCount": 2}}"#);
    let frames = Scenario::from_json(&with_a_second_display).unwrap().frames();
    assert_eq!(frames[12].snapshot, SecondSnapshot::quiet_with_the_network_in_view());
    assert_eq!(frames[12].environment, Environment { display_count: 2, ..Environment::with_nothing_out_of_view() });
}

#[test]
fn apps_the_scenario_does_not_mention_are_ordinary_signed_apps() {
    let scenario = scenario();
    assert_eq!(scenario.origin_of("Editor").signature, Signature::Developer);
    assert_eq!(scenario.origin_of("Helper").signature, Signature::Unsigned);
}

#[test]
fn the_machine_shows_one_second_at_a_time_and_then_ends() {
    let mut machine = ReplayMachine::new(&scenario());
    assert_eq!(machine.windows(), WindowsThisSecond::default(), "nothing is shown before the first second");
    assert!(machine.advance());
    let windows = machine.windows().on_screen_front_to_back;
    assert_eq!(windows.len(), 1);
    assert_eq!(windows[0].app, "Helper");
    for _ in 0..12 {
        assert!(machine.advance());
    }
    assert_eq!(machine.windows(), WindowsThisSecond::default(), "the last second has no windows");
    assert!(!machine.is_network_visible());
    assert!(!machine.advance(), "the scenario is over");
}

#[test]
fn every_port_and_clone_names_an_app_as_the_scenario_does() {
    let mut windows = ReplayMachine::new(&scenario());
    let mut focus = windows.clone();
    windows.advance();
    assert_eq!(windows.windows().on_screen_front_to_back[0].app, "Helper");
    assert_eq!(focus.focus().app.as_deref(), Some("Editor"));
}

#[test]
fn input_totals_grow_by_each_seconds_counts_from_wherever_they_started() {
    let mut machine = ReplayMachine::new(&scenario()).with_totals_starting_at(1_000_000);
    let before = machine.totals();
    machine.advance();
    assert_eq!(machine.totals().since(&before), InputCounts { keys: 3, clicks: 0, scrolls: 0 });
}

#[test]
fn a_seconds_connections_are_handed_out_once() {
    let mut machine = ReplayMachine::new(&scenario());
    machine.advance();
    assert_eq!(machine.drain().by_app.len(), 1);
    assert!(machine.drain().by_app.is_empty());
    machine.advance();
    assert_eq!(machine.drain().by_app.len(), 1);
}

const A_GAP_AND_A_CONNECTION_NO_PROGRAM_WAS_NAMED_FOR: &str = r#"{
  "name": "a-gap",
  "description": "Two seconds, then a minute not observed, then a second with a connection of a program no one could name.",
  "steps": [
    {"repeat": 2},
    {"snapshot": {"secondsNotObservedBeforeThisOne": 60, "connectionsOfProgramsThatCouldNotBeNamed": 3}}
  ],
  "expect": {}
}"#;

#[test]
fn the_time_a_machine_has_run_counts_each_second_shown_and_each_second_a_step_says_was_not_observed() {
    let mut machine =
        ReplayMachine::new(&Scenario::from_json(A_GAP_AND_A_CONNECTION_NO_PROGRAM_WAS_NAMED_FOR).unwrap());
    let mut time_at_each_second = Vec::new();
    let mut unnamed_at_each_second = Vec::new();
    while machine.advance() {
        time_at_each_second.push(machine.time_it_has_run().as_secs());
        unnamed_at_each_second.push(machine.drain().of_programs_that_could_not_be_named);
    }
    assert_eq!(time_at_each_second, [0, 1, 62]);
    assert_eq!(unnamed_at_each_second, [0, 0, 3]);
}

#[test]
fn check_evidence_this_second_reports_every_mismatch_in_words() {
    let scenario = scenario();
    let failures = scenario.check_evidence_this_second(&EvidenceThisSecond::default());
    assert_eq!(failures.len(), 2, "{failures:?}");
    assert!(failures.iter().any(|line| line.contains("Helper") && line.contains("missing")));
    assert!(failures.iter().any(|line| line.contains("expected not covered: [\"Network connections\"]")));
}

fn judged(scenario: &Scenario) -> EvidenceJudge {
    let mut judge = EvidenceJudge::at(scenario.opening.level());
    for frame in scenario.frames() {
        let evidence = judge.observe(&frame.snapshot, &frame.environment);
        judge.learn(evidence.origins_wanted.into_iter().map(|app| (app.clone(), scenario.origin_of(&app))));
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
        "begin": {"invitation": INVITATION,
                  "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false},
        "conclude": {"endedAt": "2026-12-04T10:20:00Z", "endedBy": "candidate",
                     "writtenBy": {"version": "0.2", "build": "7"}}},
      "steps":"#;
    let invitation = include_str!("../../../fixtures/formats/invitation.json").replace("\"notAllowed\"", "\"allowed\"");
    let session = session.replace("INVITATION", &invitation);
    let scenario = Scenario::from_json(&TWO_STEPS.replace("\"steps\":", &session)).unwrap();
    assert!(!scenario.opening.is_rehearsal());
    assert_eq!(scenario.opening.invitation().map(Invitation::policy), Some(Policy::Allowed));
    assert_eq!(scenario.closing.ended_by, EndedBy::Candidate);

    let refused = TWO_STEPS.replace("\"steps\":", &session.replace("\"minutes\": 45", "\"minutes\": 2"));
    assert!(Scenario::from_json(&refused).unwrap_err().contains("minutes must be 5 to 480"));
}

#[test]
fn check_session_report_passes_a_report_that_meets_the_expectations() {
    let scenario = scenario();
    let report = SessionReport::of(
        &scenario.opening,
        scenario.closing.clone(),
        judged(&scenario).evidence_over_the_session().unwrap(),
    );
    assert_eq!(scenario.check_session_report(&report), Vec::<String>::new());
}

#[test]
fn check_session_report_reports_every_mismatch_in_words() {
    let invitation = include_str!("../../../fixtures/formats/invitation.json");
    let session = format!(
        r#""session": {{"begin": {{"invitation": {invitation}, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false}}}},
      "steps":"#
    );
    let stricter = TWO_STEPS.replace("\"steps\":", &session).replace(
        r#""sessionReport": {"secondsCovered": 13, "apps": [{"app": "Helper", "hasFinding": false}]}"#,
        r#""sessionReport": {"secondsCovered": 14, "hasInvitation": false, "isRehearsal": true,
                      "endedBy": "candidate", "notCovered": [], "timeline": [],
                      "apps": [{"app": "Helper", "hasFinding": false, "isWithinPolicy": true, "microphoneSeconds": 5},
                               {"app": "Editor", "isWithinPolicy": false}, {"app": "Nowhere"}]}"#,
    );
    let scenario = Scenario::from_json(&stricter).unwrap();
    let report = SessionReport::of(
        &scenario.opening,
        scenario.closing.clone(),
        judged(&scenario).evidence_over_the_session().unwrap(),
    );
    let failures = scenario.check_session_report(&report);
    assert!(failures[6].starts_with("report: Helper: expected a finding: false, found Some("), "{}", failures[6]);
    let expected = [
        "report: expected an invitation: false, found true",
        "report: expected a rehearsal: true, found false",
        "report: expected ended by Candidate, found Schedule",
        "report: expected seconds covered: 14, found 13",
        "report: expected not covered: [], found [\"Network connections\", \"Cameras\"]",
        "report: expected the timeline [], found [FocusStretch { app: \"Editor\", from_second: 0, to_second: 12 }]",
        failures[6].as_str(),
        "report: Helper: expected within policy true, found false",
        "report: Helper: expected 5 microphone seconds, found 0",
        "report: Editor: expected a finding, found none",
        "report: Nowhere is missing",
    ];
    assert_eq!(failures, expected);
}

const ON_DEVICES: &str = r#"{
  "name": "on-devices",
  "description": "A call for twenty seconds on a sound input and a camera that programs provide.",
  "session": {"begin": {"invitation": INVITATION, "startedAt": "2026-12-04T10:02:11Z", "isRehearsal": false}},
  "steps": [{"repeat": 20, "snapshot": {
      "microphoneApps": ["Meeting"],
      "soundInputs": [{"app": "Meeting", "declaredKind": "software",
          "provider": {"identifier": "com.example.audio", "maker": "Example Audio", "isPartOfTheOperatingSystem": false}}],
      "cameras": [{"declaredKind": "software", "isInUse": true,
          "provider": {"identifier": "com.example.camera", "maker": "Example Cameras", "isPartOfTheOperatingSystem": false}}]}}],
  "expect": {"sessionReport": {"cameraAndMicrophone": EXPECTED}}
}"#;

fn on_devices_expecting(camera_and_microphone: &str) -> Scenario {
    let invitation = include_str!("../../../fixtures/formats/invitation.json");
    Scenario::from_json(&ON_DEVICES.replace("INVITATION", invitation).replace("EXPECTED", camera_and_microphone))
        .unwrap()
}

fn report_of(scenario: &Scenario) -> SessionReport {
    SessionReport::of(
        &scenario.opening,
        scenario.closing.clone(),
        judged(scenario).evidence_over_the_session().unwrap(),
    )
}

#[test]
fn the_machine_replays_the_sound_inputs_and_the_cameras_of_each_second() {
    let scenario = on_devices_expecting(r#"{"cameras": [], "soundInputs": [], "programsByName": [], "finding": null}"#);
    let mut machine = ReplayMachine::new(&scenario);
    assert_eq!(machine.cameras(), [], "nothing before the first second");
    assert_eq!(machine.activity().sound_inputs, []);
    assert!(machine.advance());
    assert_eq!(machine.cameras(), scenario.frames()[0].snapshot.cameras);
    assert_eq!(machine.cameras().len(), 1);
    assert_eq!(machine.activity().sound_inputs, scenario.frames()[0].snapshot.sound_inputs);
    assert_eq!(machine.activity().using_microphone, ["Meeting"]);
}

#[test]
fn a_step_that_does_not_say_otherwise_can_read_sound_inputs_and_cameras() {
    let unreadable = TWO_STEPS
        .replace(r#"{"snapshot": {"isNetworkVisible": false}}"#, r#"{"environment": {"canReadCameras": false}}"#);
    let frames = Scenario::from_json(&unreadable).unwrap().frames();
    assert!(frames[0].environment.can_read_cameras && frames[0].environment.can_read_sound_inputs);
    assert!(!frames[12].environment.can_read_cameras && frames[12].environment.can_read_sound_inputs);
}

#[test]
fn check_session_report_passes_camera_and_microphone_lines_that_are_as_expected_in_their_order() {
    let scenario = on_devices_expecting(
        r#"{"cameras": [{"seen": "made by Example Cameras", "measure": "20s", "note": "the face"}],
            "soundInputs": [{"app": "Meeting", "lines": [{"seen": "made by Example Audio"}]}],
            "programsByName": [],
            "finding": {"level": "suspected", "softwareDevices": "cameraAndMicrophone"}}"#,
    );
    assert_eq!(scenario.check_session_report(&report_of(&scenario)), Vec::<String>::new());
}

#[test]
fn check_session_report_reports_camera_and_microphone_lines_that_differ_are_missing_or_were_not_expected() {
    let failures_expecting = |camera_and_microphone: &str| {
        let scenario = on_devices_expecting(camera_and_microphone);
        scenario.check_session_report(&report_of(&scenario))
    };
    let nothing_expected =
        failures_expecting(r#"{"cameras": [], "soundInputs": [], "programsByName": [], "finding": null}"#);
    assert_eq!(nothing_expected.len(), 3, "{nothing_expected:?}");
    assert!(nothing_expected[0].starts_with("report: expected camera lines [], found [DeviceLine"));
    assert_eq!(nothing_expected[1], "report: expected sound inputs of [], found those of [Meeting]");
    assert_eq!(
        nothing_expected[2],
        "report: expected the camera and microphone finding None, found Some(ExpectedCameraAndMicrophoneFinding { \
         level: Suspected, software_devices: CameraAndMicrophone })"
    );

    let another_measure = failures_expecting(
        r#"{"cameras": [{"seen": "A software camera", "measure": "21s"}],
            "soundInputs": [{"app": "Meeting", "lines": [{"seen": "Took its sound from", "note": "the face"}]}],
            "programsByName": [],
            "finding": {"level": "suspected", "softwareDevices": "cameraAndMicrophone"}}"#,
    );
    assert_eq!(another_measure.len(), 2, "{another_measure:?}");
    assert!(another_measure[0].starts_with("report: expected camera lines"));
    assert!(another_measure[1].starts_with("report: Meeting: expected sound inputs [ExpectedDeviceLine"));

    let one_line_more = failures_expecting(
        r#"{"cameras": [{"seen": "A software camera"}, {"seen": "The built-in camera"}],
            "soundInputs": [{"app": "Meeting", "lines": [{"seen": "Took its sound from"}]}],
            "programsByName": [{"app": "Voicemod", "lines": []}],
            "finding": {"level": "alteredCameraOrVoice", "softwareDevices": "camera"}}"#,
    );
    assert_eq!(one_line_more.len(), 3, "{one_line_more:?}");
    assert_eq!(one_line_more[1], "report: expected programs by name of [Voicemod], found those of []");
    assert!(one_line_more[2].starts_with("report: expected the camera and microphone finding Some("));
}

#[test]
fn a_misspelt_expectation_of_the_camera_and_microphone_part_is_refused() {
    let invitation = include_str!("../../../fixtures/formats/invitation.json");
    let misspelt = ON_DEVICES.replace("INVITATION", invitation).replace(
        "EXPECTED",
        r#"{"cameras": [{"seen": "x", "measures": "20s"}], "soundInputs": [], "programsByName": [], "finding": null}"#,
    );
    assert!(Scenario::from_json(&misspelt).is_err());
    let without_a_finding = ON_DEVICES
        .replace("INVITATION", invitation)
        .replace("EXPECTED", r#"{"cameras": [], "soundInputs": [], "programsByName": []}"#);
    assert!(Scenario::from_json(&without_a_finding).unwrap_err().contains("finding"));
    let of_a_level_not_known = ON_DEVICES.replace("INVITATION", invitation).replace(
        "EXPECTED",
        r#"{"cameras": [], "soundInputs": [], "programsByName": [], "finding": {"level": "aiUse", "softwareDevices": "camera"}}"#,
    );
    assert!(Scenario::from_json(&of_a_level_not_known).is_err());
    let without_sound_inputs = ON_DEVICES.replace("INVITATION", invitation).replace("EXPECTED", r#"{"cameras": []}"#);
    assert!(Scenario::from_json(&without_sound_inputs).is_err());
}

const WHAT_A_SCENARIO_LEAVES_OUT: &str = include_str!("../../../fixtures/formats/what-a-scenario-leaves-out.json");

#[test]
fn what_a_scenario_leaves_out_is_what_the_shared_fixture_says_every_player_assumes() {
    let assumed: serde_json::Value = serde_json::from_str(WHAT_A_SCENARIO_LEAVES_OUT).unwrap();
    let scenario = Scenario::from_json(
        r#"{"name": "nothing-stated", "description": "A second that states nothing.", "steps": [{}], "expect": {}}"#,
    )
    .unwrap();
    let frame = &scenario.frames()[0];
    assert_eq!(
        scenario.opening,
        serde_json::from_value::<SessionOpening>(assumed["session"]["begin"].clone()).unwrap()
    );
    assert_eq!(
        scenario.closing,
        serde_json::from_value::<SessionClosing>(assumed["session"]["conclude"].clone()).unwrap()
    );
    assert_eq!(frame.snapshot, serde_json::from_value::<SecondSnapshot>(assumed["snapshot"].clone()).unwrap());
    assert_eq!(frame.environment, serde_json::from_value::<Environment>(assumed["environment"].clone()).unwrap());
    assert_eq!(scenario.origin_of("Anyone"), serde_json::from_value::<Origin>(assumed["origin"].clone()).unwrap());
}
