// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_application::JudgeSession;
use sapiens_domain::{
    ConcludeRefusal, EndedBy, Invitation, OriginsWanted, Provenance, SecondSnapshot, SessionClosing, SessionContext,
    SessionOpening, Signature, UtcTimestamp, WindowFact,
};
use sapiens_ports::driving::EvidenceSession;

fn at(time: &str) -> UtcTimestamp {
    UtcTimestamp::try_from(time).unwrap()
}

fn invited_under(policy: &str) -> SessionOpening {
    let invitation: Invitation = serde_json::from_str(&format!(
        r#"{{"version": 1, "id": "q3J8m0Yw2bq1sVfXkT9cUA", "company": "Northwind", "interviewer": "Dana Okafor",
            "title": "Senior engineer interview", "startsAt": "2026-12-04T10:00:00Z", "minutes": 45,
            "policy": "{policy}", "level": "standard"}}"#
    ))
    .unwrap();
    SessionOpening::invited(invitation, at("2026-12-04T10:02:11Z"))
}

fn on_schedule() -> SessionClosing {
    SessionClosing { ended_at: at("2026-12-04T10:45:00Z"), ended_by: EndedBy::Schedule }
}

fn a_window_of(app: &str) -> SecondSnapshot {
    let window = WindowFact { app: app.into(), width: 800.0, height: 800.0, ..WindowFact::default() };
    SecondSnapshot { windows: vec![window], focused_app: Some(app.into()), ..SecondSnapshot::default() }
}

fn a_hidden_window_of(app: &str) -> SecondSnapshot {
    let hidden = WindowFact { is_hidden_from_capture: true, ..a_window_of(app).windows.remove(0) };
    SecondSnapshot { windows: vec![hidden], ..SecondSnapshot::default() }
}

fn observe(session: &mut JudgeSession, seconds: usize, snapshot: &SecondSnapshot) {
    for _ in 0..seconds {
        session.observe(snapshot, &SessionContext::default());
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
fn a_concluded_session_is_over_and_nothing_of_it_is_kept() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    observe(&mut session, 30, &a_window_of("Browser"));
    assert!(session.conclude(on_schedule()).is_ok());
    assert_eq!(session.conclude(on_schedule()), Err(ConcludeRefusal::NotBegun));
    let next = session.observe(&a_window_of("Editor"), &SessionContext::default());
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
fn a_refused_conclusion_leaves_the_session_running_until_the_origin_is_learned() {
    let mut session = JudgeSession::new();
    session.begin(invited_under("notAllowed"));
    observe(&mut session, 30, &a_hidden_window_of("Helper"));
    let refusal = session.conclude(on_schedule()).unwrap_err();
    assert_eq!(refusal, ConcludeRefusal::OriginsWanted(OriginsWanted(vec!["Helper".to_string()])));

    let installed = Provenance { signature: Signature::Developer, ..Provenance::default() };
    session.learn(vec![("Helper".to_string(), installed)]);
    assert_eq!(session.conclude(on_schedule()).unwrap().session.seconds_covered, 30);
}
