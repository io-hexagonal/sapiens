// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    AppReport, Assessment, ConcludeRefusal, ConnectionBurst, EndedBy, EvidenceJudge, InputCounts, Invitation, Level,
    Provenance, SecondSnapshot, SessionClosing, SessionContext, SessionOpening, SessionReport, Signature, UtcTimestamp,
    WindowFact,
};

fn invitation_with_policy(policy: &str) -> Invitation {
    let json = format!(
        r#"{{"version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind", "interviewer": "Dana Okafor",
            "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z", "minutes": 45,
            "policy": "{policy}", "level": "standard"}}"#
    );
    serde_json::from_str(&json).unwrap()
}

fn at(time: &str) -> UtcTimestamp {
    UtcTimestamp::try_from(time).unwrap()
}

fn invited_under(policy: &str) -> SessionOpening {
    SessionOpening::invited(invitation_with_policy(policy), at("2026-12-04T10:02:11Z"))
}

fn on_schedule() -> SessionClosing {
    SessionClosing { ended_at: at("2026-12-04T10:45:00Z"), ended_by: EndedBy::Schedule }
}

fn installed() -> Provenance {
    Provenance { signature: Signature::Developer, ..Provenance::default() }
}

fn window(app: &str) -> WindowFact {
    WindowFact { app: app.into(), width: 800.0, height: 800.0, ..WindowFact::default() }
}

fn typing_in(app: &str) -> SecondSnapshot {
    SecondSnapshot {
        windows: vec![window(app)],
        focused_app: Some(app.into()),
        input: InputCounts { keys: 4, ..InputCounts::default() },
        ..SecondSnapshot::default()
    }
}

fn chatting_in_the_open(app: &str) -> SecondSnapshot {
    SecondSnapshot {
        connections: [(app.to_string(), ConnectionBurst { count: 1, hosts: vec!["chatgpt.com".into()] })].into(),
        ..typing_in(app)
    }
}

fn hiding_an_assistant(app: &str) -> SecondSnapshot {
    SecondSnapshot {
        windows: vec![WindowFact { is_normal_level: false, is_hidden_from_capture: true, ..window(app) }],
        recording_apps: vec![app.into()],
        connections: [(app.to_string(), ConnectionBurst { count: 1, hosts: vec!["api.openai.com".into()] })].into(),
        ..SecondSnapshot::default()
    }
}

fn observe(judge: &mut EvidenceJudge, seconds: usize, snapshot: &SecondSnapshot, context: &SessionContext) {
    for _ in 0..seconds {
        let report = judge.observe(snapshot, context);
        judge.learn(report.wants_origin.into_iter().map(|app| (app, installed())));
    }
}

fn session_of(opening: SessionOpening, seconds: usize, snapshot: &SecondSnapshot) -> SessionReport {
    let mut judge = EvidenceJudge::new();
    judge.begin(opening);
    observe(&mut judge, seconds, snapshot, &SessionContext::default());
    judge.conclude(on_schedule()).unwrap()
}

fn seconds_in_every_use(app: &AppReport) -> u32 {
    app.seconds_by_usage.iter().map(|total| total.seconds).sum()
}

fn is_within_policy(report: &SessionReport, app: &str) -> Option<bool> {
    let app = report.apps.iter().find(|found| found.name == app).unwrap();
    app.finding.as_ref().map(|finding| finding.is_within_policy)
}

#[test]
fn the_report_carries_the_invitation_and_the_times_the_host_gave() {
    let report = session_of(invited_under("notAllowed"), 30, &typing_in("Editor"));
    assert_eq!(report.invitation, Some(invitation_with_policy("notAllowed")));
    assert_eq!(report.session.started_at.as_str(), "2026-12-04T10:02:11Z");
    assert_eq!(report.session.ended_at.as_str(), "2026-12-04T10:45:00Z");
    assert_eq!(report.session.ended_by, EndedBy::Schedule);
    assert!(!report.session.is_rehearsal);
    assert_eq!(serde_json::to_value(&report).unwrap()["version"], 1);
}

#[test]
fn seconds_covered_counts_the_seconds_observed_and_nothing_else() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("allowed"));
    observe(&mut judge, 42, &typing_in("Editor"), &SessionContext::default());
    judge.learn([("Editor".to_string(), installed())]);
    assert_eq!(judge.conclude(on_schedule()).unwrap().session.seconds_covered, 42);
}

#[test]
fn a_session_with_nothing_observed_concludes_with_an_empty_report() {
    let report = session_of(invited_under("allowed"), 0, &SecondSnapshot::default());
    assert_eq!(report.session.seconds_covered, 0);
    assert_eq!((report.apps.len(), report.not_covered.len(), report.timeline.len()), (0, 0, 0));
}

#[test]
fn ai_in_the_open_is_within_policy_only_where_the_interviewer_allowed_ai() {
    let within = |policy: &str| {
        let report = session_of(invited_under(policy), 60, &chatting_in_the_open("Browser"));
        assert_eq!(report.apps[0].finding.as_ref().unwrap().level, Level::AiUse);
        is_within_policy(&report, "Browser")
    };
    assert_eq!(within("notAllowed"), Some(false));
    assert_eq!(within("allowedIfDisclosed"), Some(true));
    assert_eq!(within("allowed"), Some(true));
}

#[test]
fn a_hidden_assistant_is_outside_every_policy() {
    for policy in ["notAllowed", "allowedIfDisclosed", "allowed"] {
        let report = session_of(invited_under(policy), 30, &hiding_an_assistant("Helper"));
        assert_eq!(report.apps[0].finding.as_ref().unwrap().level, Level::HiddenAssistant);
        assert_eq!(is_within_policy(&report, "Helper"), Some(false), "{policy}");
    }
}

#[test]
fn a_rehearsal_with_no_invitation_has_none_in_its_report_and_no_finding_within_policy() {
    let alone = SessionOpening::rehearsal(None, at("2026-12-03T18:00:00Z"));
    let report = session_of(alone, 60, &chatting_in_the_open("Browser"));
    assert!(report.session.is_rehearsal);
    assert_eq!(report.invitation, None);
    assert_eq!(is_within_policy(&report, "Browser"), Some(false));
}

#[test]
fn a_rehearsal_under_an_invitation_is_held_to_its_policy() {
    let rehearsal = SessionOpening::rehearsal(Some(invitation_with_policy("allowed")), at("2026-12-03T18:00:00Z"));
    let report = session_of(rehearsal, 60, &chatting_in_the_open("Browser"));
    assert!(report.session.is_rehearsal);
    assert_eq!(is_within_policy(&report, "Browser"), Some(true));
}

#[test]
fn an_app_with_no_finding_has_none_in_the_report() {
    let report = session_of(invited_under("notAllowed"), 30, &typing_in("Editor"));
    assert_eq!(report.apps[0].finding, None);
}

#[test]
fn the_report_says_who_ended_the_session() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    let by_the_candidate = SessionClosing { ended_at: at("2026-12-04T10:20:00Z"), ended_by: EndedBy::Candidate };
    assert_eq!(judge.conclude(by_the_candidate).unwrap().session.ended_by, EndedBy::Candidate);
}

#[test]
fn microphone_seconds_and_seconds_by_usage_are_counted_per_app() {
    let in_a_call = SecondSnapshot {
        windows: vec![window("Editor"), window("Meeting")],
        recording_apps: vec!["Meeting".into()],
        ..typing_in("Editor")
    };
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 40, &in_a_call, &SessionContext::default());
    observe(&mut judge, 20, &typing_in("Editor"), &SessionContext::default());
    let report = judge.conclude(on_schedule()).unwrap();

    let editor = report.apps.iter().find(|app| app.name == "Editor").unwrap();
    assert_eq!(editor.usage, Assessment::ActiveUse);
    assert_eq!(editor.usage_label, "In active use");
    assert_eq!(editor.seconds_in(Assessment::ActiveUse), 60);
    assert_eq!(editor.seconds_by_usage[0].label, "In active use");
    assert_eq!(editor.microphone_seconds, 0);

    let meeting = report.apps.iter().find(|app| app.name == "Meeting").unwrap();
    assert_eq!(meeting.microphone_seconds, 40);
    assert_eq!(seconds_in_every_use(meeting), 60);
}

#[test]
fn apps_are_listed_most_actively_used_over_the_session_first() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 40, &typing_in("Editor"), &SessionContext::default());
    observe(&mut judge, 10, &typing_in("Browser"), &SessionContext::default());
    let report = judge.conclude(on_schedule()).unwrap();
    let names: Vec<&str> = report.apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["Editor", "Browser"], "the app in use when the session ended is not listed first for that");
}

#[test]
fn an_app_forgotten_after_going_quiet_is_still_in_the_report_with_its_seconds() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 30, &typing_in("Notes"), &SessionContext::default());
    observe(&mut judge, 300, &typing_in("Editor"), &SessionContext::default());
    let live = judge.observe(&typing_in("Editor"), &SessionContext::default());
    assert!(live.apps.iter().all(|app| app.name != "Notes"), "forgotten while the session runs");

    let report = judge.conclude(on_schedule()).unwrap();
    let notes = report.apps.iter().find(|app| app.name == "Notes").unwrap();
    assert_eq!(notes.usage, Assessment::Idle);
    assert!(notes.seconds_in(Assessment::ActiveUse) >= 30);
    assert_eq!(seconds_in_every_use(notes), 149, "every second it was known for, until it was forgotten");
    assert_eq!(notes.finding, None);
}

#[test]
fn an_app_that_comes_back_after_being_forgotten_keeps_the_seconds_from_before() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 30, &typing_in("Notes"), &SessionContext::default());
    observe(&mut judge, 300, &typing_in("Editor"), &SessionContext::default());
    observe(&mut judge, 20, &typing_in("Notes"), &SessionContext::default());
    let report = judge.conclude(on_schedule()).unwrap();
    let all_named_notes: Vec<_> = report.apps.iter().filter(|app| app.name == "Notes").collect();
    assert_eq!(all_named_notes.len(), 1);
    assert_eq!(seconds_in_every_use(all_named_notes[0]), 149 + 20);
    assert_eq!(all_named_notes[0].usage, Assessment::ActiveUse);
}

#[test]
fn the_timeline_merges_consecutive_seconds_and_leaves_out_seconds_with_no_app_in_focus() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 20, &typing_in("Meeting"), &SessionContext::default());
    observe(&mut judge, 30, &typing_in("Editor"), &SessionContext::default());
    observe(&mut judge, 10, &SecondSnapshot::default(), &SessionContext::default());
    observe(&mut judge, 15, &typing_in("Editor"), &SessionContext::default());
    let report = judge.conclude(on_schedule()).unwrap();
    let stretches: Vec<(&str, u64, u64)> =
        report.timeline.iter().map(|stretch| (stretch.app.as_str(), stretch.from_second, stretch.to_second)).collect();
    assert_eq!(stretches, [("Meeting", 0, 20), ("Editor", 20, 50), ("Editor", 60, 75)]);
    assert_eq!(report.session.seconds_covered, 75);
}

#[test]
fn what_was_not_covered_at_any_time_is_in_the_report_with_how_long_it_lasted() {
    let two_displays = SessionContext { display_count: 2, ..SessionContext::default() };
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 90, &typing_in("Editor"), &two_displays);
    observe(&mut judge, 30, &typing_in("Editor"), &SessionContext::default());
    let report = judge.conclude(on_schedule()).unwrap();
    assert_eq!(report.not_covered.len(), 1);
    assert_eq!(report.not_covered[0].what, "A second display");
    assert_eq!(report.not_covered[0].detail, "Connected for 1m 30s. What it showed is not known.");
}

#[test]
fn a_session_that_was_not_begun_cannot_be_concluded() {
    let mut judge = EvidenceJudge::new();
    judge.observe(&typing_in("Editor"), &SessionContext::default());
    assert_eq!(judge.conclude(on_schedule()), Err(ConcludeRefusal::NotBegun));
}

#[test]
fn a_concluded_session_is_over_and_nothing_of_it_is_kept() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 30, &chatting_in_the_open("Browser"), &SessionContext::default());
    assert!(judge.conclude(on_schedule()).is_ok());
    assert_eq!(judge.conclude(on_schedule()), Err(ConcludeRefusal::NotBegun));
    let next = judge.observe(&typing_in("Editor"), &SessionContext::default());
    assert_eq!(next.apps.len(), 1, "the browser of the concluded session is gone");
}

#[test]
fn a_session_is_not_concluded_while_an_origin_is_wanted_so_no_finding_is_left_out() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    for _ in 0..30 {
        judge.observe(&hiding_an_assistant("Helper"), &SessionContext::default());
    }
    let refusal = judge.conclude(on_schedule()).unwrap_err();
    assert_eq!(refusal, ConcludeRefusal::OriginsWanted(vec!["Helper".to_string()]));
    assert!(refusal.to_string().contains("Helper"));

    judge.learn([("Helper".to_string(), installed())]);
    let report = judge.conclude(on_schedule()).unwrap();
    assert_eq!(report.apps[0].finding.as_ref().unwrap().level, Level::HiddenAssistant);
}

#[test]
fn beginning_a_session_forgets_the_one_before() {
    let mut judge = EvidenceJudge::new();
    judge.begin(invited_under("notAllowed"));
    observe(&mut judge, 30, &chatting_in_the_open("Browser"), &SessionContext::default());
    judge.begin(invited_under("allowed"));
    let report = judge.conclude(on_schedule()).unwrap();
    assert_eq!(report.session.seconds_covered, 0);
    assert_eq!(report.apps.len(), 0);
}

#[test]
fn the_report_survives_a_round_trip_as_json() {
    let report = session_of(invited_under("notAllowed"), 30, &hiding_an_assistant("Helper"));
    let json = serde_json::to_string(&report).unwrap();
    assert_eq!(serde_json::from_str::<SessionReport>(&json).unwrap(), report);
}
