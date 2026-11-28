// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::invitation_link::{link_that_opens_the_app, link_the_interviewer_sends, payload_of};
use sapiens_domain::{base64url, Invitation};

/// # Errors
/// Says why when the link is neither form of an invitation link, or the invitation in it is not valid.
pub fn invitation_from_link(link: &str) -> Result<Invitation, String> {
    let payload = payload_of(link).ok_or("the link is not an invitation link")?;
    let json = base64url::decode(payload).ok_or("the invitation in the link is not base64url without padding")?;
    serde_json::from_slice(&json).map_err(|refusal| format!("the invitation in the link is not valid: {refusal}"))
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
