// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::CStr;

use sapiens_domain::{base64url, Invitation};
use sapiens_ffi::{
    free_string, invitation_from_link, invitation_from_link_json, invitation_from_link_raw,
    invitation_link_that_opens_the_app, invitation_link_the_interviewer_sends,
};

const INVITATION: &str = r#"{"version":1,"id":"q3J8m0Yw2bq1sVfXkT9cUA","company":"Nørthwind","interviewer":"Dana Okafor","title":"Senior engineer interview","startsAt":"2026-12-04T10:00:00Z","minutes":45,"policy":"notAllowed","level":"standard"}"#;

fn invitation() -> Invitation {
    serde_json::from_str(INVITATION).unwrap()
}

fn link_carrying(json: &str) -> String {
    format!("sapiens://invite/{}", base64url::encode(json.as_bytes()))
}

fn value(json: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap()
}

#[test]
fn the_payload_is_the_invitation_as_utf8_json_in_base64url_without_padding() {
    let link = invitation_link_that_opens_the_app(&invitation());
    let payload = link.strip_prefix("sapiens://invite/").unwrap();
    assert!(!payload.contains(['=', '+', '/']), "{payload}");
    let json = String::from_utf8(base64url::decode(payload).unwrap()).unwrap();
    assert_eq!(json, INVITATION);
}

#[test]
fn an_invitation_survives_the_trip_through_either_form_of_the_link() {
    let from_the_interviewer = invitation_link_the_interviewer_sends("sapiens.example", &invitation());
    assert!(from_the_interviewer.starts_with("https://sapiens.example/join/#"), "{from_the_interviewer}");
    assert_eq!(invitation_from_link(&from_the_interviewer), Ok(invitation()));
    assert_eq!(invitation_from_link(&invitation_link_that_opens_the_app(&invitation())), Ok(invitation()));
}

#[test]
fn a_link_that_is_not_an_invitation_link_is_refused() {
    let refusal = invitation_from_link("https://sapiens.example/report/#abc").unwrap_err();
    assert_eq!(refusal, "the link is not an invitation link");
}

#[test]
fn a_payload_that_is_not_base64url_is_refused() {
    let refusal = invitation_from_link("sapiens://invite/not+base64url==").unwrap_err();
    assert_eq!(refusal, "the invitation in the link is not base64url without padding");
}

#[test]
fn a_payload_that_is_not_a_valid_invitation_is_refused_with_the_reason() {
    let refused = [
        (INVITATION.replace("\"version\":1", "\"version\":2"), "version 2 is not known"),
        (INVITATION.replace("\"minutes\":45", "\"minutes\":4"), "minutes must be 5 to 480"),
        (INVITATION.replace("\"level\"", "\"depth\""), "depth"),
        (INVITATION.replace("Dana Okafor", ""), "interviewer must be 1 to 120 characters"),
        ("not json".to_string(), "expected"),
    ];
    for (json, reason) in refused {
        let refusal = invitation_from_link(&link_carrying(&json)).unwrap_err();
        assert!(
            refusal.starts_with("the invitation in the link is not valid") && refusal.contains(reason),
            "{refusal}"
        );
    }
    let not_utf8 = format!("sapiens://invite/{}", base64url::encode(&[0xff, 0xfe]));
    assert!(invitation_from_link(&not_utf8).is_err());
}

#[test]
fn the_json_call_answers_with_the_invitation_or_an_error() {
    let request = serde_json::json!({"link": invitation_link_that_opens_the_app(&invitation())}).to_string();
    assert_eq!(value(&invitation_from_link_json(&request))["invitation"], value(INVITATION));

    let not_a_link = value(&invitation_from_link_json(r#"{"link": "https://example.com"}"#));
    assert_eq!(not_a_link["error"], "the link is not an invitation link");
    let misspelt = value(&invitation_from_link_json(r#"{"url": "sapiens://invite/abc"}"#));
    assert!(misspelt["error"].as_str().unwrap().contains("the invitation link request is not valid"));
}

fn reply(pointer: *mut std::ffi::c_char) -> serde_json::Value {
    assert!(!pointer.is_null(), "a reply is always returned");
    let text = unsafe { CStr::from_ptr(pointer) }.to_str().unwrap().to_owned();
    unsafe { free_string(pointer) };
    value(&text)
}

#[test]
fn the_raw_call_reads_a_link_and_answers_bad_pointers_and_bytes_with_an_error() {
    let request = serde_json::json!({"link": invitation_link_that_opens_the_app(&invitation())}).to_string();
    let not_utf8 = [0xff_u8, 0xfe];
    unsafe {
        assert_eq!(reply(invitation_from_link_raw(request.as_ptr(), request.len()))["invitation"], value(INVITATION));
        assert!(reply(invitation_from_link_raw(std::ptr::null(), 0))["error"].is_string());
        assert!(reply(invitation_from_link_raw(not_utf8.as_ptr(), not_utf8.len()))["error"].is_string());
    }
}
