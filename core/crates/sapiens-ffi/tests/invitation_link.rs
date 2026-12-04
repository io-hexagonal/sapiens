// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use common::{reply_read_then_freed, value};

use adapter_replay::invitation_links::{link_that_opens_the_app, link_the_interviewer_sends};
use sapiens_domain::{base64url, Invitation};
use sapiens_ffi::c_interface::{invitation_from_link_json, invitation_from_link_raw};
use sapiens_ffi::documents::{invitation_from_link, LinkRefusalReason};
use serde::Deserialize;
use serde_json::Value;

const INVITATION_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/invitation.json");
const INVITATION_CASES: &str = include_str!("../../../fixtures/formats/invitation-cases.json");
const LINKS_AS_THE_SITE_WRITES_THEM: &str = include_str!("../../../fixtures/formats/invitation-links.json");

const INVITATION: &str = r#"{"version":1,"id":"q3J8m0Yw2bq1sVfXkT9cUA","company":"Nørthwind","logo":null,"interviewer":"Dana Okafor","interviewerEmail":"dana.okafor@northwind.example","title":"Senior engineer interview","startsAt":"2026-12-04T10:00:00Z","minutes":45,"policy":"notAllowed","level":"standard","reportKey":"BFFcPW6545a5BNP-yn9U_c0MwemXvzddylFa0KbDtANfRTa-OlDzGPv5pUdZAqIhUCvvDVfgjFOyzApW8X2fk1Q"}"#;

fn invitation() -> Invitation {
    serde_json::from_str(INVITATION).unwrap()
}

fn link_carrying(json: &str) -> String {
    format!("sapiens://invite/{}", base64url::encode(json.as_bytes()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SharedCase {
    case: String,
    #[serde(default)]
    set: serde_json::Map<String, Value>,
    #[serde(default)]
    remove: Vec<String>,
    link: Option<String>,
    refusal: Option<String>,
}

impl SharedCase {
    fn link(&self) -> String {
        if let Some(link) = &self.link {
            return link.clone();
        }
        let mut document: Value = serde_json::from_str(INVITATION_AS_SPECIFIED).unwrap();
        for (pointer, value) in &self.set {
            let (holder, field) = pointer.rsplit_once('/').unwrap();
            document.pointer_mut(holder).unwrap()[field] = value.clone();
        }
        for pointer in &self.remove {
            let (holder, field) = pointer.rsplit_once('/').unwrap();
            document.pointer_mut(holder).unwrap().as_object_mut().unwrap().remove(field);
        }
        link_carrying(&document.to_string())
    }
}

fn reason_on_the_wire(reason: LinkRefusalReason) -> String {
    serde_json::to_value(reason).unwrap().as_str().unwrap().to_string()
}

#[test]
fn the_payload_is_the_invitation_as_utf8_json_in_base64url_without_padding() {
    let link = link_that_opens_the_app(&invitation()).unwrap();
    let payload = link.strip_prefix("sapiens://invite/").unwrap();
    assert!(!payload.contains(['=', '+', '/']), "{payload}");
    let json = String::from_utf8(base64url::decode(payload).unwrap()).unwrap();
    assert_eq!(json, INVITATION);
}

#[test]
fn an_invitation_survives_the_trip_through_either_form_of_the_link() {
    let from_the_interviewer = link_the_interviewer_sends("sapiens.example", &invitation()).unwrap();
    assert!(from_the_interviewer.starts_with("https://sapiens.example/join/#"), "{from_the_interviewer}");
    assert_eq!(invitation_from_link(&from_the_interviewer), Ok(invitation()));
    assert_eq!(invitation_from_link(&link_that_opens_the_app(&invitation()).unwrap()), Ok(invitation()));
}

#[test]
fn both_links_the_site_writes_carry_the_invitation_they_were_made_for() {
    let links: Value = serde_json::from_str(LINKS_AS_THE_SITE_WRITES_THEM).unwrap();
    let as_specified: Invitation = serde_json::from_str(INVITATION_AS_SPECIFIED).unwrap();
    for form in ["linkTheInterviewerSends", "linkThatOpensTheApp"] {
        assert_eq!(invitation_from_link(links[form].as_str().unwrap()), Ok(as_specified.clone()), "{form}");
    }
}

#[test]
fn every_shared_invitation_case_is_refused_for_the_reason_the_site_gives() {
    let cases: Vec<SharedCase> = serde_json::from_str(INVITATION_CASES).unwrap();
    let refused_for_another_reason: Vec<String> = cases
        .iter()
        .filter(|case| {
            let reason = invitation_from_link(&case.link()).err().map(|refusal| reason_on_the_wire(refusal.reason));
            reason != case.refusal
        })
        .map(|case| case.case.clone())
        .collect();
    assert_eq!(refused_for_another_reason, Vec::<String>::new());
}

#[test]
fn a_link_that_is_not_an_invitation_link_carries_no_invitation() {
    let refusal = invitation_from_link("https://sapiens.example/report/#abc").unwrap_err();
    assert_eq!(refusal.reason, LinkRefusalReason::Missing);
    assert_eq!(refusal.problems, ["the link is not an invitation link"]);
}

#[test]
fn a_payload_that_is_not_base64url_cannot_be_read() {
    let refusal = invitation_from_link("sapiens://invite/not+base64url==").unwrap_err();
    assert_eq!(refusal.reason, LinkRefusalReason::Unreadable);
    assert_eq!(refusal.problems, ["the invitation in the link is not base64url without padding"]);
}

#[test]
fn a_payload_that_is_not_a_valid_invitation_is_refused_with_its_problem() {
    let refused = [
        (
            INVITATION.replace("\"version\":1", "\"version\":2"),
            LinkRefusalReason::UnknownVersion,
            "version 2 is not known",
        ),
        (INVITATION.replace("\"minutes\":45", "\"minutes\":4"), LinkRefusalReason::Invalid, "minutes must be 5 to 480"),
        (INVITATION.replace("\"level\"", "\"depth\""), LinkRefusalReason::Invalid, "depth"),
        (INVITATION.replace("Dana Okafor", ""), LinkRefusalReason::Invalid, "interviewer must be 1 to 120 characters"),
        ("not json".to_string(), LinkRefusalReason::Unreadable, "expected"),
    ];
    for (json, reason, problem) in refused {
        let refusal = invitation_from_link(&link_carrying(&json)).unwrap_err();
        assert_eq!(refusal.reason, reason, "{json}");
        assert!(refusal.problems.iter().any(|said| said.contains(problem)), "{:?}", refusal.problems);
    }
}

#[test]
fn the_json_call_answers_with_the_invitation_its_refusal_or_an_error() {
    let request = serde_json::json!({"link": link_that_opens_the_app(&invitation()).unwrap()}).to_string();
    let answered = value(&invitation_from_link_json(&request));
    assert_eq!(answered["invitation"], value(INVITATION));
    assert_eq!(
        answered["secondsASessionLasts"],
        value(INVITATION)["minutes"].as_u64().unwrap() * 60,
        "how long a session under it lasts, which only the core counts"
    );

    let not_a_link = value(&invitation_from_link_json(r#"{"link": "https://example.com"}"#));
    assert_eq!(
        not_a_link,
        serde_json::json!({"refusal": {"reason": "missing", "problems": ["the link is not an invitation link"]}})
    );
    let misspelt = value(&invitation_from_link_json(r#"{"url": "sapiens://invite/abc"}"#));
    assert!(misspelt["error"].as_str().unwrap().contains("the invitation link request is not valid"));
}

#[test]
fn the_raw_call_reads_a_link_and_answers_bad_pointers_and_bytes_with_an_error() {
    let request = serde_json::json!({"link": link_that_opens_the_app(&invitation()).unwrap()}).to_string();
    let not_utf8 = [0xff_u8, 0xfe];
    unsafe {
        assert_eq!(
            reply_read_then_freed(invitation_from_link_raw(request.as_ptr(), request.len()))["invitation"],
            value(INVITATION)
        );
        assert!(reply_read_then_freed(invitation_from_link_raw(std::ptr::null(), 0))["error"].is_string());
        assert!(reply_read_then_freed(invitation_from_link_raw(not_utf8.as_ptr(), not_utf8.len()))["error"].is_string());
    }
}
