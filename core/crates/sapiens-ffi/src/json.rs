// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{
    Invitation, Provenance, Report, SecondSnapshot, SessionClosing, SessionContext, SessionOpening, SessionReport,
};
use sapiens_ports::driving::EvidenceSession;
use serde::{Deserialize, Serialize};

use crate::invitation_link::invitation_from_link;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ObserveRequest {
    snapshot: SecondSnapshot,
    #[serde(default)]
    context: SessionContext,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LearnRequest {
    origins: BTreeMap<String, Provenance>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct InvitationLinkRequest {
    link: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Reply {
    Report(Report),
    Session(SessionOpening),
    SessionReport(SessionReport),
    Invitation(Invitation),
    Error(String),
}

impl Reply {
    fn into_json(self) -> String {
        // A reply is plain data with string keys, which always serializes; the fallback is
        // there so that this function cannot fail whatever a future field holds.
        serde_json::to_string(&self)
            .unwrap_or_else(|_| r#"{"error":"the reply could not be written as JSON"}"#.to_string())
    }
}

/// The reply for a failure, as JSON.
pub(crate) fn error_json(message: impl Into<String>) -> String {
    Reply::Error(message.into()).into_json()
}

/// One second of observations in, the verdicts out.
pub fn observe_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<ObserveRequest>(request) {
        Ok(request) => Reply::Report(session.observe(&request.snapshot, &request.context)).into_json(),
        Err(error) => error_json(format!("the observe request is not valid: {error}")),
    }
}

/// Where apps come from in, the verdicts out again.
pub fn learn_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<LearnRequest>(request) {
        Ok(request) => Reply::Report(session.learn(request.origins.into_iter().collect())).into_json(),
        Err(error) => error_json(format!("the learn request is not valid: {error}")),
    }
}

pub fn begin_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<SessionOpening>(request) {
        Ok(opening) => {
            session.begin(opening.clone());
            Reply::Session(opening).into_json()
        }
        Err(refusal) => error_json(format!("the begin request is not valid: {refusal}")),
    }
}

pub fn conclude_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<SessionClosing>(request) {
        Ok(closing) => match session.conclude(closing) {
            Ok(report) => Reply::SessionReport(report).into_json(),
            Err(refusal) => error_json(format!("the session was not concluded: {refusal}")),
        },
        Err(refusal) => error_json(format!("the conclude request is not valid: {refusal}")),
    }
}

pub fn invitation_from_link_json(request: &str) -> String {
    match serde_json::from_str::<InvitationLinkRequest>(request) {
        Ok(request) => match invitation_from_link(&request.link) {
            Ok(invitation) => Reply::Invitation(invitation).into_json(),
            Err(refusal) => error_json(refusal),
        },
        Err(refusal) => error_json(format!("the invitation link request is not valid: {refusal}")),
    }
}
