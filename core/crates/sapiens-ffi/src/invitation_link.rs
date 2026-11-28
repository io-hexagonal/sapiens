// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::invitation_link::{link_that_opens_the_app, link_the_interviewer_sends, payload_of};
use sapiens_domain::{base64url, FormatVersion, Invitation};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkRefusalReason {
    Missing,
    Unreadable,
    UnknownVersion,
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkRefusal {
    pub reason: LinkRefusalReason,
    pub problems: Vec<String>,
}

impl LinkRefusal {
    fn because(reason: LinkRefusalReason, problem: impl Into<String>) -> Self {
        Self { reason, problems: vec![problem.into()] }
    }
}

/// # Errors
/// Says why, by the site's reasons, when the link carries no invitation, or one that cannot be read, is of a version
/// not known, or is not valid.
pub fn invitation_from_link(link: &str) -> Result<Invitation, LinkRefusal> {
    let payload = payload_of(link)
        .ok_or_else(|| LinkRefusal::because(LinkRefusalReason::Missing, "the link is not an invitation link"))?;
    let json = base64url::decode(payload).ok_or_else(|| {
        LinkRefusal::because(
            LinkRefusalReason::Unreadable,
            "the invitation in the link is not base64url without padding",
        )
    })?;
    let value: Value = serde_json::from_slice(&json).map_err(|refusal| {
        LinkRefusal::because(
            LinkRefusalReason::Unreadable,
            format!("the invitation in the link is not JSON: {refusal}"),
        )
    })?;
    if let Some(version) = value.get("version").filter(|version| !is_a_known_version(version)) {
        return Err(LinkRefusal::because(LinkRefusalReason::UnknownVersion, format!("version {version} is not known")));
    }
    serde_json::from_slice(&json).map_err(|refusal| {
        LinkRefusal::because(LinkRefusalReason::Invalid, format!("the invitation in the link is not valid: {refusal}"))
    })
}

fn is_a_known_version(version: &Value) -> bool {
    serde_json::from_value::<FormatVersion>(version.clone()).is_ok()
}

pub fn invitation_link_the_interviewer_sends(site: &str, invitation: &Invitation) -> String {
    link_the_interviewer_sends(site, &payload_carrying(invitation))
}

pub fn invitation_link_that_opens_the_app(invitation: &Invitation) -> String {
    link_that_opens_the_app(&payload_carrying(invitation))
}

fn payload_carrying(invitation: &Invitation) -> String {
    base64url::encode(serde_json::to_string(invitation).unwrap_or_default().as_bytes())
}
