// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::invitation_link::{APP_LINK_START, JOIN_PAGE, WEB_LINK_START};
use sapiens_domain::{base64url, Invitation};

/// # Errors
/// Says why the invitation could not be written as JSON.
pub fn link_the_interviewer_sends(site: &str, invitation: &Invitation) -> Result<String, serde_json::Error> {
    Ok(format!("{WEB_LINK_START}{site}{JOIN_PAGE}{}", payload_carrying(invitation)?))
}

/// # Errors
/// Says why the invitation could not be written as JSON.
pub fn link_that_opens_the_app(invitation: &Invitation) -> Result<String, serde_json::Error> {
    Ok(format!("{APP_LINK_START}{}", payload_carrying(invitation)?))
}

fn payload_carrying(invitation: &Invitation) -> Result<String, serde_json::Error> {
    Ok(base64url::encode(serde_json::to_string(invitation)?.as_bytes()))
}

#[cfg(test)]
mod tests {
    use sapiens_domain::invitation_link::payload_of;

    use super::*;

    fn invitation() -> Invitation {
        serde_json::from_str(include_str!("../../../fixtures/formats/invitation.json")).unwrap()
    }

    #[test]
    fn the_two_forms_are_written_as_the_site_writes_them_and_carry_the_same_invitation() {
        let as_the_site_writes_them: serde_json::Value =
            serde_json::from_str(include_str!("../../../fixtures/formats/invitation-links.json")).unwrap();
        let from_the_interviewer = link_the_interviewer_sends("sapiens.example", &invitation()).unwrap();
        let to_the_app = link_that_opens_the_app(&invitation()).unwrap();
        assert_eq!(from_the_interviewer, as_the_site_writes_them["linkTheInterviewerSends"]);
        assert_eq!(to_the_app, as_the_site_writes_them["linkThatOpensTheApp"]);
        let payload = payload_of(&to_the_app).unwrap();
        assert_eq!(payload_of(&from_the_interviewer), Some(payload));
        let carried: Invitation = serde_json::from_slice(&base64url::decode(payload).unwrap()).unwrap();
        assert_eq!(carried, invitation());
    }
}
