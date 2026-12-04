// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use sapiens_application::JudgeSession;
use sapiens_domain::{
    ConcludeRefusal, EndedBy, Environment, Origin, OriginsWanted, ReportWriter, SecondSnapshot, SessionClosing,
    SessionOpening, Signature, UtcTimestamp, WindowFact,
};
use sapiens_ports::driving::EvidenceSession;

fn at(time: &str) -> UtcTimestamp {
    UtcTimestamp::try_from(time).unwrap()
}

fn invited_under(policy: &str) -> SessionOpening {
    let mut invitation: serde_json::Value =
        serde_json::from_str(include_str!("../../../fixtures/formats/invitation.json")).unwrap();
    invitation["policy"] = policy.into();
    SessionOpening::invited(serde_json::from_value(invitation).unwrap(), at("2026-12-04T10:02:11Z"))
}

fn written_by() -> ReportWriter {
    ReportWriter::stating("0.1", "1").unwrap()
}

fn on_schedule() -> SessionClosing {
    SessionClosing { ended_at: at("2026-12-04T10:45:00Z"), ended_by: EndedBy::Schedule, written_by: written_by() }
}

fn a_window_of(app: &str) -> SecondSnapshot {
    let window = WindowFact { app: app.into(), width: 800.0, height: 800.0, ..WindowFact::default() };
    SecondSnapshot {
        windows: vec![window],
        focused_app: Some(app.into()),
        ..SecondSnapshot::quiet_with_the_network_in_view()
    }
}

fn a_hidden_window_of(app: &str) -> SecondSnapshot {
    let hidden = WindowFact { is_hidden_from_capture: true, ..a_window_of(app).windows.remove(0) };
    SecondSnapshot { windows: vec![hidden], ..SecondSnapshot::quiet_with_the_network_in_view() }
}

fn installed() -> Origin {
    Origin { signature: Signature::Developer, ..Origin::default() }
}

fn observe(session: &mut JudgeSession, seconds: usize, snapshot: &SecondSnapshot) {
    for _ in 0..seconds {
        let evidence = session.observe(snapshot, &Environment::with_nothing_out_of_view());
        session.learn(evidence.origins_wanted.into_iter().map(|app| (app, installed())).collect());
    }
}

fn observe_without_answering(session: &mut JudgeSession, seconds: usize, snapshot: &SecondSnapshot) {
    for _ in 0..seconds {
        session.observe(snapshot, &Environment::with_nothing_out_of_view());
    }
}

#[test]
fn a_session_that_was_not_begun_cannot_be_concluded() {
    let mut session = JudgeSession::new();
    observe(&mut session, 1, &a_window_of("Editor"));
    assert_eq!(session.conclude(on_schedule()), Err(ConcludeRefusal::NotBegun));
}

#[test]
fn the_report_is_made_under_the_invitation_the_session_began_with() {
    let mut session = JudgeSession::new();
    let opening = invited_under("allowedIfDisclosed");
    session.begin(opening.clone());
    observe(&mut session, 30, &a_window_of("Editor"));
    let report = session.conclude(on_schedule()).unwrap();
    assert_eq!(report.invitation.as_ref(), opening.invitation());
    assert_eq!(report.session.started_at, *opening.started_at());
    assert_eq!(report.session.seconds_covered, 30);
}

#[test]
fn a_session_at_the_standard_level_says_live_and_in_its_report_that_the_level_leaves_the_network_out() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    let unseen = SecondSnapshot { is_network_visible: false, ..a_window_of("Editor") };
    let live = session.observe(&unseen, &Environment::with_nothing_out_of_view());
    observe(&mut session, 29, &unseen);
    let report = session.conclude(on_schedule()).unwrap();
    for spot in [&live.not_covered[0], &report.not_covered[0]] {
        assert_eq!(
            (spot.what.as_str(), spot.detail.as_str()),
            ("Network connections", "Not observed at the Standard level.")
        );
    }
}

#[test]
fn a_concluded_session_is_over_and_nothing_of_it_is_kept() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    observe(&mut session, 30, &a_window_of("Browser"));
    assert!(session.conclude(on_schedule()).is_ok());
    assert_eq!(session.conclude(on_schedule()), Err(ConcludeRefusal::NotBegun));
    let next = session.observe(&a_window_of("Editor"), &Environment::with_nothing_out_of_view());
    assert_eq!(next.apps.len(), 1, "the browser of the concluded session is gone");
}

#[test]
fn beginning_a_session_forgets_the_one_before() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    observe(&mut session, 30, &a_window_of("Browser"));
    session.begin(invited_under("allowed"));
    let report = session.conclude(on_schedule()).unwrap();
    assert_eq!(report.session.seconds_covered, 0);
    assert_eq!(report.apps.len(), 0);
}

#[test]
fn restarting_the_rules_keeps_the_session_and_its_report_says_what_was_lost() {
    let mut session = JudgeSession::new();
    let opening = invited_under("notAllowed");
    session.begin(opening.clone());
    observe(&mut session, 1100, &a_window_of("Browser"));
    session.restart_rules();
    let first_second_after = session.observe(&a_window_of("Editor"), &Environment::with_nothing_out_of_view());
    assert_eq!(first_second_after.not_covered[0].what, "The evidence rules");
    assert_eq!(first_second_after.apps.len(), 1, "the browser seen before the restart is gone");
    observe(&mut session, 29, &a_window_of("Editor"));

    let report = session.conclude(on_schedule()).unwrap();
    assert_eq!(report.invitation.as_ref(), opening.invitation());
    assert_eq!(report.session.seconds_covered, 30);
    assert_eq!(
        report.not_covered[0].detail,
        "Restarted after an error, 18m 20s into the session. What was seen before then is not in this report."
    );
}

#[test]
fn a_refused_conclusion_leaves_the_session_running_until_the_origin_is_learned() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    observe_without_answering(&mut session, 30, &a_hidden_window_of("Helper"));
    let refusal = session.conclude(on_schedule()).unwrap_err();
    assert_eq!(refusal, ConcludeRefusal::OriginsWanted(OriginsWanted(vec!["Helper".to_string()])));

    session.learn(vec![("Helper".to_string(), installed())]);
    assert_eq!(session.conclude(on_schedule()).unwrap().session.seconds_covered, 30);
}

#[test]
fn a_session_whose_clock_went_back_is_still_concluded_with_the_times_the_host_stated() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    observe(&mut session, 5, &a_window_of("Editor"));
    let before_it_started =
        SessionClosing { ended_at: at("2026-12-04T10:00:00Z"), ended_by: EndedBy::Candidate, written_by: written_by() };
    let report = session.conclude(before_it_started).unwrap();
    assert_eq!(report.session.started_at.as_str(), "2026-12-04T10:02:11Z");
    assert_eq!(report.session.ended_at.as_str(), "2026-12-04T10:00:00Z");
    assert_eq!(report.session.seconds_covered, 5, "a report with odd times is worth more than no report");
}
