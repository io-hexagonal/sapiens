// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use common::{installed, window};
use sapiens_domain::{
    AiFindingLevel, AppReport, Camera, CameraAndMicrophone, CameraAndMicrophoneLevel, ConnectionBurst,
    DeclaredDeviceKind, DeviceProvider, EndedBy, Environment, EvidenceJudge, InputCounts, Invitation, Origin,
    OriginsWanted, ReportWriter, SecondSnapshot, SessionClosing, SessionOpening, SessionReport, Signature,
    SoftwareDevices, SoundInput, Usage, UtcTimestamp, WindowFact,
};

const INVITATION_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/invitation.json");

fn invitation_with_policy(policy: &str) -> Invitation {
    let mut invitation: serde_json::Value = serde_json::from_str(INVITATION_AS_SPECIFIED).unwrap();
    invitation["policy"] = policy.into();
    serde_json::from_value(invitation).unwrap()
}

fn at(time: &str) -> UtcTimestamp {
    UtcTimestamp::try_from(time).unwrap()
}

fn invited_under(policy: &str) -> SessionOpening {
    SessionOpening::invited(invitation_with_policy(policy), at("2026-12-04T10:02:11Z"))
}

fn written_by() -> ReportWriter {
    ReportWriter::stating("0.1", "1").unwrap()
}

fn what_is_not_covered(report: &SessionReport) -> Vec<&str> {
    report.not_covered.iter().map(|spot| spot.what.as_str()).collect()
}

fn on_schedule() -> SessionClosing {
    SessionClosing { ended_at: at("2026-12-04T10:45:00Z"), ended_by: EndedBy::Schedule, written_by: written_by() }
}

fn typing_in(app: &str) -> SecondSnapshot {
    SecondSnapshot {
        windows: vec![window(app)],
        focused_app: Some(app.into()),
        input: InputCounts { keys: 4, ..InputCounts::default() },
        ..SecondSnapshot::quiet_with_the_network_in_view()
    }
}

fn chatting_in_the_open(app: &str) -> SecondSnapshot {
    SecondSnapshot {
        connections: [(app.to_string(), ConnectionBurst { count: 1, destinations: vec!["chatgpt.com".into()] })].into(),
        ..typing_in(app)
    }
}

fn hiding_an_assistant(app: &str) -> SecondSnapshot {
    SecondSnapshot {
        windows: vec![WindowFact { is_normal_level: false, is_hidden_from_capture: true, ..window(app) }],
        microphone_apps: vec![app.into()],
        connections: [(app.to_string(), ConnectionBurst { count: 1, destinations: vec!["api.openai.com".into()] })]
            .into(),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    }
}

fn observe(judge: &mut EvidenceJudge, seconds: usize, snapshot: &SecondSnapshot, environment: &Environment) {
    for _ in 0..seconds {
        let report = judge.observe(snapshot, environment);
        judge.learn(report.origins_wanted.into_iter().map(|app| (app, installed())));
    }
}

fn reported(judge: &EvidenceJudge, opening: &SessionOpening, closing: SessionClosing) -> SessionReport {
    SessionReport::of(opening, closing, judge.evidence_over_the_session().unwrap())
}

fn session_of(opening: &SessionOpening, seconds: usize, snapshot: &SecondSnapshot) -> SessionReport {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, seconds, snapshot, &Environment::with_nothing_out_of_view());
    reported(&judge, opening, on_schedule())
}

fn seconds_in(app: &AppReport, usage: Usage) -> u32 {
    app.seconds_by_usage.iter().filter(|total| total.usage == usage).map(|total| total.seconds).sum()
}

fn seconds_in_every_use(app: &AppReport) -> u32 {
    app.seconds_by_usage.iter().map(|total| total.seconds).sum()
}

fn quiet_seconds_until_forgotten(judge: &mut EvidenceJudge, app: &str) -> u32 {
    const LONGER_THAN_AN_APP_IS_REMEMBERED: u32 = 300;
    (0..LONGER_THAN_AN_APP_IS_REMEMBERED)
        .find(|_| {
            let live = judge.observe(&typing_in("Editor"), &Environment::with_nothing_out_of_view());
            judge.learn(live.origins_wanted.into_iter().map(|wanted| (wanted, installed())));
            live.apps.iter().all(|known| known.name != app)
        })
        .expect("forgotten while the session runs")
}

fn is_within_policy(report: &SessionReport, app: &str) -> Option<bool> {
    let app = report.apps.iter().find(|found| found.name == app).unwrap();
    app.finding.as_ref().map(|finding| finding.is_within_policy)
}

#[test]
fn the_report_carries_the_invitation_and_the_times_the_host_gave() {
    let report = session_of(&invited_under("notAllowed"), 30, &typing_in("Editor"));
    assert_eq!(report.invitation, Some(invitation_with_policy("notAllowed")));
    assert_eq!(report.session.started_at.as_str(), "2026-12-04T10:02:11Z");
    assert_eq!(report.session.ended_at.as_str(), "2026-12-04T10:45:00Z");
    assert_eq!(report.session.ended_by, EndedBy::Schedule);
    assert!(!report.session.is_rehearsal);
    assert_eq!(serde_json::to_value(&report).unwrap()["version"], 3);
}

fn on_a_camera_and_a_microphone_that_programs_provide() -> SecondSnapshot {
    let provider = |identifier: &str, maker: &str| {
        Some(DeviceProvider {
            identifier: identifier.into(),
            maker: Some(maker.into()),
            is_part_of_the_operating_system: false,
        })
    };
    SecondSnapshot {
        microphone_apps: vec!["Meeting".into()],
        sound_inputs: vec![SoundInput {
            app: "Meeting".into(),
            declared_kind: DeclaredDeviceKind::Software,
            provider: provider("com.example.audio", "Example Audio"),
            is_also_a_sound_output_of_the_app: false,
        }],
        cameras: vec![Camera {
            declared_kind: DeclaredDeviceKind::Software,
            provider: provider("com.example.camera", "Example Cameras"),
            is_in_use: Some(true),
        }],
        ..typing_in("Editor")
    }
}

#[test]
fn the_report_of_a_session_states_the_camera_and_sound_inputs_as_facts_with_their_level_and_no_app_finding() {
    let report = session_of(&invited_under("notAllowed"), 60, &on_a_camera_and_a_microphone_that_programs_provide());
    let stated = report.camera_and_microphone.as_ref().unwrap();
    assert_eq!(stated.cameras[0].seen, "A software camera was on, made by Example Cameras");
    assert_eq!(stated.cameras[0].measure.as_deref(), Some("1m 00s"));
    assert_eq!(stated.sound_inputs[0].app, "Meeting");
    assert_eq!(
        stated.sound_inputs[0].lines[0].seen,
        "Took its sound from a software microphone, made by Example Audio"
    );
    assert!(report.apps.iter().all(|app| app.finding.is_none()), "{:?}", report.apps);
    let finding = stated.finding.as_ref().unwrap();
    assert_eq!(
        (finding.level, finding.label.as_str(), finding.software_devices),
        (CameraAndMicrophoneLevel::Suspected, "Worth a closer look", SoftwareDevices::CameraAndMicrophone)
    );
}

#[test]
fn the_evidence_of_each_second_carries_no_camera_or_sound_input() {
    let mut judge = EvidenceJudge::new();
    let mut last_second = None;
    for _ in 0..60 {
        last_second =
            Some(judge.observe(
                &on_a_camera_and_a_microphone_that_programs_provide(),
                &Environment::with_nothing_out_of_view(),
            ));
        judge.learn([("Editor".to_string(), installed()), ("Meeting".to_string(), installed())]);
    }
    let said = serde_json::to_string(&last_second.unwrap()).unwrap();
    for word in ["camera", "Camera", "provided by a program", "Example", "software", "Software", "altered"] {
        assert!(!said.contains(word), "\"{word}\" in what the person running Sapiens is shown: {said}");
    }
}

#[test]
fn the_report_of_a_rehearsal_carries_no_camera_or_microphone_line_and_none_of_what_they_left_uncovered() {
    let rehearsal = SessionOpening::rehearsal(None, at("2026-12-03T18:00:00Z"));
    let mut on_devices = on_a_camera_and_a_microphone_that_programs_provide();
    on_devices.cameras.push(Camera {
        declared_kind: DeclaredDeviceKind::External,
        provider: None,
        is_in_use: Some(true),
    });
    let rehearsed = session_of(&rehearsal, 60, &on_devices);
    assert_eq!(rehearsed.camera_and_microphone, Some(CameraAndMicrophone::default()));
    assert_eq!(rehearsed.not_covered, []);
    let session = session_of(&invited_under("notAllowed"), 60, &on_devices);
    assert_eq!(what_is_not_covered(&session), ["A camera that was on"]);
}

#[test]
fn a_host_that_cannot_read_the_devices_has_that_listed_as_not_covered_and_nothing_stated() {
    let mut judge = EvidenceJudge::new();
    let unreadable = Environment {
        can_read_sound_inputs: false,
        can_read_cameras: false,
        ..Environment::with_nothing_out_of_view()
    };
    observe(&mut judge, 30, &typing_in("Editor"), &unreadable);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(report.camera_and_microphone, Some(CameraAndMicrophone::default()));
    assert_eq!(
        report.not_covered.iter().map(|spot| spot.what.as_str()).collect::<Vec<_>>(),
        ["Which microphone each app used", "Cameras"]
    );
}

#[test]
fn cameras_that_could_not_be_read_for_a_while_and_were_never_listed_after_are_not_covered_once() {
    let without_cameras = Environment { can_read_cameras: false, ..Environment::with_nothing_out_of_view() };
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 5, &typing_in("Editor"), &without_cameras);
    observe(&mut judge, 55, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(what_is_not_covered(&report), ["Cameras"]);
    assert_eq!(report.not_covered[0].detail, "Which cameras exist and whether one was on could not be read for 5s.");
}

#[test]
fn seconds_covered_counts_the_seconds_observed_and_nothing_else() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 42, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    judge.learn([("Editor".to_string(), installed())]);
    assert_eq!(reported(&judge, &invited_under("allowed"), on_schedule()).session.seconds_covered, 42);
}

#[test]
fn a_session_with_nothing_observed_concludes_with_an_empty_report() {
    let report = session_of(&invited_under("allowed"), 0, &SecondSnapshot::quiet_with_the_network_in_view());
    assert_eq!(report.session.seconds_covered, 0);
    assert_eq!((report.apps.len(), report.not_covered.len(), report.timeline.len()), (0, 0, 0));
}

#[test]
fn ai_in_the_open_is_within_policy_only_where_the_interviewer_allowed_ai() {
    let within = |policy: &str| {
        let report = session_of(&invited_under(policy), 60, &chatting_in_the_open("Browser"));
        assert_eq!(report.apps[0].finding.as_ref().unwrap().level, AiFindingLevel::AiUse);
        is_within_policy(&report, "Browser")
    };
    assert_eq!(within("notAllowed"), Some(false));
    assert_eq!(within("allowedIfDisclosed"), Some(true));
    assert_eq!(within("allowed"), Some(true));
}

#[test]
fn a_hidden_assistant_is_outside_every_policy() {
    for policy in ["notAllowed", "allowedIfDisclosed", "allowed"] {
        let report = session_of(&invited_under(policy), 30, &hiding_an_assistant("Helper"));
        assert_eq!(report.apps[0].finding.as_ref().unwrap().level, AiFindingLevel::HiddenAssistant);
        assert_eq!(is_within_policy(&report, "Helper"), Some(false), "{policy}");
    }
}

#[test]
fn a_rehearsal_with_no_invitation_has_none_in_its_report_and_leaves_out_what_was_found() {
    let alone = SessionOpening::rehearsal(None, at("2026-12-03T18:00:00Z"));
    let report = session_of(&alone, 60, &chatting_in_the_open("Browser"));
    assert!(report.session.is_rehearsal);
    assert_eq!(report.invitation, None);
    assert_eq!(report.apps[0].name, "Browser");
    assert_eq!(report.apps[0].finding, None);
}

#[test]
fn a_rehearsal_under_an_invitation_leaves_out_what_a_session_under_it_would_report() {
    let rehearsal = SessionOpening::rehearsal(Some(invitation_with_policy("notAllowed")), at("2026-12-03T18:00:00Z"));
    let hiding = SecondSnapshot { ..hiding_an_assistant("Helper") };
    let rehearsed = session_of(&rehearsal, 30, &hiding);
    let observed = session_of(&invited_under("notAllowed"), 30, &hiding);
    assert!(rehearsed.session.is_rehearsal);
    assert_eq!(observed.apps[0].finding.as_ref().unwrap().level, AiFindingLevel::HiddenAssistant);
    assert_eq!((&rehearsed.apps[0].finding, &rehearsed.apps[0].icon), (&None, &None));
    assert_eq!(rehearsed.apps[0].microphone_seconds, observed.apps[0].microphone_seconds);
    assert_eq!(rehearsed.not_covered, []);
    assert_eq!(
        what_is_not_covered(&observed),
        ["Cameras", "A microphone of an app"],
        "what the devices left uncovered is not in a rehearsal"
    );
    serde_json::from_value::<SessionReport>(serde_json::to_value(&rehearsed).unwrap()).unwrap();
}

#[test]
fn an_app_with_no_finding_has_none_in_the_report() {
    let report = session_of(&invited_under("notAllowed"), 30, &typing_in("Editor"));
    assert_eq!(report.apps[0].finding, None);
}

#[test]
fn the_report_says_who_ended_the_session() {
    let judge = EvidenceJudge::new();
    let by_the_candidate =
        SessionClosing { ended_at: at("2026-12-04T10:20:00Z"), ended_by: EndedBy::Candidate, written_by: written_by() };
    assert_eq!(reported(&judge, &invited_under("notAllowed"), by_the_candidate).session.ended_by, EndedBy::Candidate);
}

#[test]
fn microphone_seconds_and_seconds_by_usage_are_counted_per_app() {
    let in_a_call = SecondSnapshot {
        windows: vec![window("Editor"), window("Meeting")],
        microphone_apps: vec!["Meeting".into()],
        ..typing_in("Editor")
    };
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 40, &in_a_call, &Environment::with_nothing_out_of_view());
    observe(&mut judge, 20, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());

    let editor = report.apps.iter().find(|app| app.name == "Editor").unwrap();
    assert_eq!(editor.usage_at_the_end, Usage::ActiveUse);
    assert_eq!(editor.usage_at_the_end_label, "In active use");
    assert_eq!(seconds_in(editor, Usage::ActiveUse), 60);
    assert_eq!(editor.seconds_by_usage[0].label, "In active use");
    assert_eq!(editor.microphone_seconds, 0);

    let meeting = report.apps.iter().find(|app| app.name == "Meeting").unwrap();
    assert_eq!(meeting.microphone_seconds, 40);
    assert_eq!(seconds_in_every_use(meeting), 60);
}

#[test]
fn apps_are_listed_most_actively_used_over_the_session_first() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 40, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    observe(&mut judge, 10, &typing_in("Browser"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let names: Vec<&str> = report.apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["Editor", "Browser"], "the app in use when the session ended is not listed first for that");
}

#[test]
fn an_app_forgotten_after_going_quiet_is_still_in_the_report_with_its_seconds() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 30, &typing_in("Notes"), &Environment::with_nothing_out_of_view());
    let known_while_quiet = quiet_seconds_until_forgotten(&mut judge, "Notes");

    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let notes = report.apps.iter().find(|app| app.name == "Notes").unwrap();
    assert_eq!(notes.usage_at_the_end, Usage::Idle);
    assert!(seconds_in(notes, Usage::ActiveUse) >= 30);
    assert_eq!(
        seconds_in_every_use(notes),
        30 + known_while_quiet,
        "every second it was known for, until it was forgotten"
    );
    assert_eq!(notes.finding, None);
}

#[test]
fn an_app_that_comes_back_after_being_forgotten_keeps_the_seconds_from_before() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 30, &typing_in("Notes"), &Environment::with_nothing_out_of_view());
    let known_while_quiet = quiet_seconds_until_forgotten(&mut judge, "Notes");
    observe(&mut judge, 20, &typing_in("Notes"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let all_named_notes: Vec<_> = report.apps.iter().filter(|app| app.name == "Notes").collect();
    assert_eq!(all_named_notes.len(), 1);
    assert_eq!(seconds_in_every_use(all_named_notes[0]), 30 + known_while_quiet + 20);
    assert_eq!(all_named_notes[0].usage_at_the_end, Usage::ActiveUse);
}

#[test]
fn the_timeline_merges_consecutive_seconds_and_leaves_out_seconds_with_no_app_in_focus() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 20, &typing_in("Meeting"), &Environment::with_nothing_out_of_view());
    observe(&mut judge, 30, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    observe(
        &mut judge,
        10,
        &SecondSnapshot::quiet_with_the_network_in_view(),
        &Environment::with_nothing_out_of_view(),
    );
    observe(&mut judge, 15, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let stretches: Vec<(&str, u64, u64)> =
        report.timeline.iter().map(|stretch| (stretch.app.as_str(), stretch.from_second, stretch.to_second)).collect();
    assert_eq!(stretches, [("Meeting", 0, 20), ("Editor", 20, 50), ("Editor", 60, 75)]);
    assert_eq!(report.session.seconds_covered, 75);
}

fn after_seconds_not_observed(seconds: u32, snapshot: &SecondSnapshot) -> SecondSnapshot {
    SecondSnapshot { seconds_not_observed_before_this_one: seconds, ..snapshot.clone() }
}

#[test]
fn time_not_observed_keeps_its_place_in_the_timeline_so_no_stretch_bridges_it() {
    let mut judge = EvidenceJudge::new();
    let anywhere = Environment::with_nothing_out_of_view();
    observe(&mut judge, 600, &typing_in("Editor"), &anywhere);
    observe(&mut judge, 1, &after_seconds_not_observed(1800, &typing_in("Editor")), &anywhere);
    observe(&mut judge, 599, &typing_in("Editor"), &anywhere);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let stretches: Vec<(&str, u64, u64)> =
        report.timeline.iter().map(|stretch| (stretch.app.as_str(), stretch.from_second, stretch.to_second)).collect();
    assert_eq!(stretches, [("Editor", 0, 600), ("Editor", 2400, 3000)]);
    assert_eq!(report.session.seconds_covered, 1200, "only the seconds observed are covered");
}

#[test]
fn how_long_before_the_end_a_window_hid_counts_the_time_not_observed_since() {
    let mut judge = EvidenceJudge::new();
    let anywhere = Environment::with_nothing_out_of_view();
    observe(&mut judge, 30, &hiding_an_assistant("Helper"), &anywhere);
    observe(&mut judge, 1, &after_seconds_not_observed(1800, &typing_in("Editor")), &anywhere);
    observe(&mut judge, 9, &typing_in("Editor"), &anywhere);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let helper = report.apps.iter().find(|app| app.name == "Helper").unwrap();
    let last_on_screen = helper
        .finding
        .as_ref()
        .unwrap()
        .evidence
        .iter()
        .find(|line| line.seen == "Windows that screen capture cannot see were last on screen")
        .and_then(|line| line.measure.clone());
    assert_eq!(last_on_screen.as_deref(), Some("30m 10s before the end"));
}

#[test]
fn what_was_not_covered_at_any_time_is_in_the_report_with_how_long_it_lasted() {
    let two_displays = Environment { display_count: 2, ..Environment::with_nothing_out_of_view() };
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 90, &typing_in("Editor"), &two_displays);
    observe(&mut judge, 30, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(what_is_not_covered(&report), ["A second display", "Cameras"]);
    assert_eq!(report.not_covered[0].detail, "Connected for 1m 30s. What it showed is not known.");
}

#[test]
fn windows_said_to_hide_from_capture_are_not_evidence_in_the_seconds_that_could_not_be_read() {
    let unreadable =
        Environment { can_read_whether_windows_hide_from_capture: false, ..Environment::with_nothing_out_of_view() };
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 120, &hiding_an_assistant("Helper"), &unreadable);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(report.apps[0].finding.as_ref().unwrap().level, AiFindingLevel::AiUse);
    assert_eq!(
        what_is_not_covered(&report),
        ["Windows hidden from screen sharing", "Cameras", "A microphone of an app"],
        "the app that hides also listens, and no sound input was listed for it"
    );
    assert_eq!(report.not_covered[0].detail, "Whether a window hid from screen sharing could not be read throughout.");

    observe(&mut judge, 10, &hiding_an_assistant("Helper"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(report.apps[0].finding.as_ref().unwrap().level, AiFindingLevel::HiddenAssistant);
    assert_eq!(report.not_covered[0].detail, "Whether a window hid from screen sharing could not be read for 2m 00s.");
}

#[test]
fn evidence_is_withheld_while_an_origin_is_wanted_so_no_finding_is_left_out() {
    let mut judge = EvidenceJudge::new();
    for _ in 0..30 {
        judge.observe(&hiding_an_assistant("Helper"), &Environment::with_nothing_out_of_view());
    }
    let refusal = judge.evidence_over_the_session().unwrap_err();
    assert_eq!(refusal, OriginsWanted(vec!["Helper".to_string()]));
    assert!(refusal.to_string().contains("Helper"));

    judge.learn([("Helper".to_string(), installed())]);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(report.apps[0].finding.as_ref().unwrap().level, AiFindingLevel::HiddenAssistant);
}

#[test]
fn the_report_survives_a_round_trip_as_json() {
    let report = session_of(&invited_under("notAllowed"), 30, &hiding_an_assistant("Helper"));
    let json = serde_json::to_string(&report).unwrap();
    assert_eq!(serde_json::from_str::<SessionReport>(&json).unwrap(), report);
}

#[test]
fn rules_restarted_after_an_error_report_only_the_seconds_after_and_say_what_was_lost() {
    let mut before = EvidenceJudge::new();
    observe(&mut before, 90, &chatting_in_the_open("Browser"), &Environment::with_nothing_out_of_view());
    observe(&mut before, 10, &typing_in("Editor"), &Environment::with_nothing_out_of_view());

    let mut after = before.restarted();
    let first_second = after.observe(&typing_in("Editor"), &Environment::with_nothing_out_of_view());
    assert_eq!(first_second.not_covered[0].what, "The evidence rules");
    assert!(first_second.not_covered[0].detail.starts_with("Restarted after an error, 1m 40s into the session."));
    observe(&mut after, 29, &typing_in("Editor"), &Environment::with_nothing_out_of_view());

    let report = reported(&after, &invited_under("notAllowed"), on_schedule());
    assert_eq!(report.session.seconds_covered, 30);
    assert_eq!(what_is_not_covered(&report), ["The evidence rules", "Cameras"]);
    assert_eq!(
        report.not_covered[0].detail,
        "Restarted after an error, 1m 40s into the session. What was seen before then is not in this report."
    );
    assert!(report.apps.iter().all(|app| app.name != "Browser"), "what was seen before the restart is gone");
}

#[test]
fn after_a_restart_of_the_rules_the_timeline_still_counts_from_the_start_of_the_session() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 100, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let mut judge = judge.restarted();
    observe(&mut judge, 30, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge, &invited_under("allowed"), on_schedule());
    assert_eq!(report.timeline.len(), 1);
    assert_eq!((report.timeline[0].from_second, report.timeline[0].to_second), (100, 130));
}

#[test]
fn a_second_restart_of_the_rules_counts_from_the_start_of_the_session() {
    let mut judge = EvidenceJudge::new();
    observe(&mut judge, 60, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let mut judge = judge.restarted();
    observe(&mut judge, 60, &typing_in("Editor"), &Environment::with_nothing_out_of_view());
    let report = reported(&judge.restarted(), &invited_under("allowed"), on_schedule());
    assert_eq!(report.session.seconds_covered, 0);
    assert!(report.not_covered[0].detail.starts_with("Restarted after an error, 2m 00s into the session."));
}

fn part_of_the_operating_system() -> Origin {
    Origin { is_part_of_the_operating_system: true, ..installed() }
}

fn busy(app: &str, snapshot: SecondSnapshot) -> SecondSnapshot {
    let mut cpu_by_app = snapshot.cpu_by_app.clone();
    cpu_by_app.insert(app.to_string(), 5.0);
    SecondSnapshot { cpu_by_app, ..snapshot }
}

fn observe_answering(
    judge: &mut EvidenceJudge,
    seconds: usize,
    snapshot: &SecondSnapshot,
    origin_of: fn(&str) -> Origin,
) {
    for _ in 0..seconds {
        let report = judge.observe(snapshot, &Environment::with_nothing_out_of_view());
        judge.learn(report.origins_wanted.into_iter().map(|app| {
            let origin = origin_of(&app);
            (app, origin)
        }));
    }
}

fn names_listed(report: &SessionReport) -> Vec<&str> {
    report.apps.iter().map(|app| app.name.as_str()).collect()
}

fn only_the_biome_agent_is_part_of_the_operating_system(app: &str) -> Origin {
    if app == "BiomeAgent" {
        part_of_the_operating_system()
    } else {
        installed()
    }
}

#[test]
fn a_part_of_the_operating_system_that_was_never_in_active_or_passive_use_and_bears_on_nothing_is_left_out_and_counted()
{
    let mut judge = EvidenceJudge::new();
    let snapshot = busy("BiomeAgent", busy("helperd", typing_in("Editor")));
    observe_answering(&mut judge, 30, &snapshot, only_the_biome_agent_is_part_of_the_operating_system);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(names_listed(&report), ["Editor", "helperd"]);
    assert_eq!(report.parts_of_the_operating_system_left_out, 1);
}

#[test]
fn a_part_of_the_operating_system_that_was_in_active_or_passive_use_or_bears_on_a_finding_is_listed() {
    let mut judge = EvidenceJudge::new();
    let snapshot = SecondSnapshot {
        connections: [(
            "assistantd".to_string(),
            ConnectionBurst { count: 1, destinations: vec!["api.openai.com".into()] },
        )]
        .into(),
        microphone_apps: vec!["corespeechd".into()],
        ..typing_in("Finder")
    };
    observe_answering(&mut judge, 30, &snapshot, |_| part_of_the_operating_system());
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    let mut names = names_listed(&report);
    names.sort_unstable();
    assert_eq!(names, ["Finder", "assistantd", "corespeechd"]);
    assert_eq!(report.parts_of_the_operating_system_left_out, 0);
    let assistant = report.apps.iter().find(|app| app.name == "assistantd").unwrap();
    assert_eq!(assistant.finding.as_ref().unwrap().level, AiFindingLevel::AiUse);
}

#[test]
fn an_app_is_left_out_only_when_every_answer_about_it_said_it_is_part_of_the_operating_system() {
    let mut judge = EvidenceJudge::new();
    let snapshot = busy("BiomeAgent", busy("agent", typing_in("Editor")));
    let origin_of = |app: &str| if app == "Editor" { installed() } else { part_of_the_operating_system() };
    observe_answering(&mut judge, 30, &snapshot, origin_of);
    judge.learn([("agent".to_string(), Origin { signature: Signature::Unsigned, ..Origin::default() })]);
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(names_listed(&report), ["Editor", "agent"]);
    assert_eq!(report.parts_of_the_operating_system_left_out, 1);

    let mut not_known = EvidenceJudge::new();
    observe_answering(&mut not_known, 30, &busy("BiomeAgent", typing_in("Editor")), |_| Origin::default());
    let report = reported(&not_known, &invited_under("notAllowed"), on_schedule());
    assert_eq!(
        names_listed(&report),
        ["Editor", "BiomeAgent"],
        "an origin that could not be read leaves an app listed"
    );
}

#[test]
fn a_part_of_the_operating_system_forgotten_after_going_quiet_is_still_left_out_and_counted() {
    let mut judge = EvidenceJudge::new();
    let origin_of = only_the_biome_agent_is_part_of_the_operating_system;
    observe_answering(&mut judge, 10, &busy("BiomeAgent", typing_in("Editor")), origin_of);
    observe_answering(&mut judge, 300, &typing_in("Editor"), origin_of);
    let live = judge.observe(&typing_in("Editor"), &Environment::with_nothing_out_of_view());
    assert!(live.apps.iter().all(|app| app.name != "BiomeAgent"), "forgotten while the session runs");
    let report = reported(&judge, &invited_under("notAllowed"), on_schedule());
    assert_eq!(names_listed(&report), ["Editor"]);
    assert_eq!(report.parts_of_the_operating_system_left_out, 1);
}
