// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::BTreeMap;

use sapiens_domain::{
    not_covered_by_the_machine, BlindSpot, Environment, EvidenceThisSecond, Invitation, Origin, SecondSnapshot,
    SessionClosing, SessionOpening, SessionReport,
};
use sapiens_ports::driving::EvidenceSession;
use serde::{Deserialize, Serialize};

use crate::invitation_link::{invitation_from_link, LinkRefusal};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ObserveRequest {
    snapshot: SecondSnapshot,
    environment: Environment,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LearnRequest {
    origins: BTreeMap<String, Origin>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct InvitationLinkRequest {
    link: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MachineRequest {
    environment: Environment,
}

const REPLY_WHEN_A_REPLY_CANNOT_BE_WRITTEN_AS_JSON: &str = r#"{"error":"the reply could not be written as JSON"}"#;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Reply {
    EvidenceThisSecond(EvidenceThisSecond),
    Opening(SessionOpening),
    Invitation(Invitation),
    Refusal(LinkRefusal),
    NotCovered(Vec<BlindSpot>),
    Error(String),
}

impl Reply {
    fn into_json(self) -> String {
        serde_json::to_string(&self).unwrap_or_else(|_| REPLY_WHEN_A_REPLY_CANNOT_BE_WRITTEN_AS_JSON.to_string())
    }
}

/// # Errors
/// Says why the report could not be written as JSON.
pub fn session_report_document(report: &SessionReport) -> Result<String, String> {
    serde_json::to_string(report).map_err(|refusal| refusal.to_string())
}

pub(crate) fn error_json(message: impl Into<String>) -> String {
    Reply::Error(message.into()).into_json()
}

pub fn observe_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<ObserveRequest>(request) {
        Ok(request) => Reply::EvidenceThisSecond(session.observe(&request.snapshot, &request.environment)).into_json(),
        Err(refusal) => error_json(format!("the observe request is not valid: {refusal}")),
    }
}

pub fn learn_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<LearnRequest>(request) {
        Ok(request) => Reply::EvidenceThisSecond(session.learn(request.origins.into_iter().collect())).into_json(),
        Err(refusal) => error_json(format!("the learn request is not valid: {refusal}")),
    }
}

pub fn begin_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<SessionOpening>(request) {
        Ok(opening) => {
            session.begin(opening.clone());
            Reply::Opening(opening).into_json()
        }
        Err(refusal) => error_json(format!("the begin request is not valid: {refusal}")),
    }
}

pub fn conclude_json(session: &mut dyn EvidenceSession, request: &str) -> String {
    match serde_json::from_str::<SessionClosing>(request) {
        Ok(closing) => match session.conclude(closing) {
            Ok(report) => session_report_document(&report)
                .unwrap_or_else(|_| REPLY_WHEN_A_REPLY_CANNOT_BE_WRITTEN_AS_JSON.to_string()),
            Err(refusal) => error_json(format!("the session was not concluded: {refusal}")),
        },
        Err(refusal) => error_json(format!("the conclude request is not valid: {refusal}")),
    }
}

pub fn invitation_from_link_json(request: &str) -> String {
    match serde_json::from_str::<InvitationLinkRequest>(request) {
        Ok(request) => match invitation_from_link(&request.link) {
            Ok(invitation) => Reply::Invitation(invitation).into_json(),
            Err(refusal) => Reply::Refusal(refusal).into_json(),
        },
        Err(refusal) => error_json(format!("the invitation link request is not valid: {refusal}")),
    }
}

pub fn not_covered_by_the_machine_json(request: &str) -> String {
    match serde_json::from_str::<MachineRequest>(request) {
        Ok(request) => Reply::NotCovered(not_covered_by_the_machine(&request.environment)).into_json(),
        Err(refusal) => error_json(format!("the machine request is not valid: {refusal}")),
    }
}
