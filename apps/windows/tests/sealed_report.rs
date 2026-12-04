// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use p256::{PublicKey, SecretKey};
use sapiens_domain::{base64url, Invitation};
use sapiens_windows::sealed_report::{
    seal, ReportSealer, SealRefusal, BYTE_COUNT_OF_A_BUCKET, BYTE_COUNT_OF_THE_KEY, BYTE_COUNT_OF_THE_NONCE,
    BYTE_COUNT_OF_THE_STATED_LENGTH, MARKER_OF_A_SEALED_REPORT, VERSION_OF_THE_SEAL,
};
use sha2::Sha256;

const REPORT: &str = include_str!("../../../core/fixtures/formats/report.json");
const INVITATION: &str = include_str!("../../../core/fixtures/formats/invitation.json");
const SEALED_CASES: &str = include_str!("../../../core/fixtures/formats/sealed-report-cases.json");
const BYTE_COUNT_OF_A_POINT: usize = 65;
const BYTE_COUNT_OF_THE_TAG: usize = 16;
const BYTE_COUNT_OF_THE_VERSION: usize = 1;
const FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT: u8 = 4;

fn invitation() -> Invitation {
    serde_json::from_str(INVITATION).unwrap()
}

fn byte_count_of_the_header() -> usize {
    MARKER_OF_A_SEALED_REPORT.len() + BYTE_COUNT_OF_THE_VERSION + invitation().id_bytes().len()
}

fn byte_count_of_the_clear_part() -> usize {
    byte_count_of_the_header() + BYTE_COUNT_OF_A_POINT
}

fn invitation_with(field: &str, value: &str) -> Invitation {
    let mut fields: serde_json::Value = serde_json::from_str(INVITATION).unwrap();
    fields[field] = serde_json::Value::String(value.to_string());
    serde_json::from_value(fields).unwrap()
}

fn reading_key_and_report_key() -> (Vec<u8>, Vec<u8>) {
    let cases: serde_json::Value = serde_json::from_str(SEALED_CASES).unwrap();
    let kept_key = cases["keptKey"].as_str().unwrap();
    let parts: Vec<&str> = kept_key.split('.').collect();
    (base64url::decode(parts[1]).unwrap(), base64url::decode(parts[2]).unwrap())
}

fn opened_as_the_interviewer_would(sealed: &[u8]) -> Option<Vec<u8>> {
    let (reading_key, report_key) = reading_key_and_report_key();
    let (clear_part, encrypted_and_tag) = sealed.split_at_checked(byte_count_of_the_clear_part())?;
    let (header, ephemeral_point) = clear_part.split_at(byte_count_of_the_header());
    let secret = p256::ecdh::diffie_hellman(
        SecretKey::from_slice(&reading_key).ok()?.to_nonzero_scalar(),
        PublicKey::from_sec1_bytes(ephemeral_point).ok()?.as_affine(),
    );
    let mut key_and_nonce = [0u8; BYTE_COUNT_OF_THE_KEY + BYTE_COUNT_OF_THE_NONCE];
    Hkdf::<Sha256>::new(Some(&[ephemeral_point, &report_key].concat()), secret.raw_secret_bytes())
        .expand(header, &mut key_and_nonce)
        .ok()?;
    let (key, nonce) = key_and_nonce.split_at(BYTE_COUNT_OF_THE_KEY);
    let padded = Aes256Gcm::new_from_slice(key)
        .ok()?
        .decrypt(&Nonce::try_from(nonce).ok()?, Payload { msg: encrypted_and_tag, aad: clear_part })
        .ok()?;
    let (stated_length, the_rest) = padded.split_at_checked(BYTE_COUNT_OF_THE_STATED_LENGTH)?;
    let length = u32::from_be_bytes(stated_length.try_into().ok()?) as usize;
    miniz_oxide::inflate::decompress_to_vec(the_rest.get(..length)?).ok()
}

#[test]
fn a_sealed_report_opens_with_the_reading_key_to_the_bytes_the_core_wrote() {
    let sealed = seal(REPORT.as_bytes(), &invitation()).unwrap();
    assert_eq!(opened_as_the_interviewer_would(&sealed).as_deref(), Some(REPORT.as_bytes()));
}

#[test]
fn a_sealed_report_is_the_marker_the_version_the_id_a_point_whole_buckets_and_a_tag() {
    let sealed = seal(REPORT.as_bytes(), &invitation()).unwrap();
    assert_eq!(sealed.len(), byte_count_of_the_clear_part() + BYTE_COUNT_OF_A_BUCKET + BYTE_COUNT_OF_THE_TAG);
    assert_eq!(&sealed[..MARKER_OF_A_SEALED_REPORT.len()], MARKER_OF_A_SEALED_REPORT);
    assert_eq!(sealed[MARKER_OF_A_SEALED_REPORT.len()], VERSION_OF_THE_SEAL);
    assert_eq!(
        sealed[MARKER_OF_A_SEALED_REPORT.len() + BYTE_COUNT_OF_THE_VERSION..byte_count_of_the_header()],
        invitation().id_bytes()[..],
        "the id of the invitation"
    );
    assert_eq!(sealed[byte_count_of_the_header()], FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT);
}

#[test]
fn two_seals_of_one_report_share_nothing_after_the_header() {
    let (first, second) =
        (seal(REPORT.as_bytes(), &invitation()).unwrap(), seal(REPORT.as_bytes(), &invitation()).unwrap());
    assert_eq!(first[..byte_count_of_the_header()], second[..byte_count_of_the_header()]);
    assert_ne!(
        first[byte_count_of_the_header()..byte_count_of_the_clear_part()],
        second[byte_count_of_the_header()..byte_count_of_the_clear_part()]
    );
    assert_ne!(first[byte_count_of_the_clear_part()..], second[byte_count_of_the_clear_part()..]);
}

#[test]
fn a_report_with_a_finding_and_one_with_none_seal_to_the_same_length() {
    let mut without_apps: serde_json::Value = serde_json::from_str(REPORT).unwrap();
    without_apps["apps"] = serde_json::json!([]);
    let shorter = serde_json::to_vec(&without_apps).unwrap();
    assert_eq!(seal(&shorter, &invitation()).unwrap().len(), seal(REPORT.as_bytes(), &invitation()).unwrap().len());
}

#[test]
fn a_sealed_report_with_one_byte_changed_does_not_open() {
    let sealed = seal(REPORT.as_bytes(), &invitation()).unwrap();
    for place in [
        0,
        MARKER_OF_A_SEALED_REPORT.len(),
        byte_count_of_the_header() - 1,
        byte_count_of_the_clear_part(),
        sealed.len() - 1,
    ] {
        let mut changed = sealed.clone();
        changed[place] ^= 1;
        assert_eq!(opened_as_the_interviewer_would(&changed), None, "byte {place} changed");
    }
}

#[test]
fn a_report_key_that_is_no_point_on_the_curve_is_refused() {
    let off_the_curve =
        base64url::encode(&[&[FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT][..], &[1u8; BYTE_COUNT_OF_A_POINT - 1]].concat());
    let invitation = invitation_with("reportKey", &off_the_curve);
    assert_eq!(ReportSealer::of(&invitation).err(), Some(SealRefusal::ReportKeyIsNoPointOnTheCurve));
    assert_eq!(seal(REPORT.as_bytes(), &invitation), Err(SealRefusal::ReportKeyIsNoPointOnTheCurve));
}

#[test]
fn what_is_sealed_for_an_invitation_whose_key_was_read_before_the_session_opens_with_the_reading_key() {
    let invitation = invitation();
    let sealed = ReportSealer::of(&invitation).unwrap().seal(REPORT.as_bytes()).unwrap();
    assert_eq!(opened_as_the_interviewer_would(&sealed).as_deref(), Some(REPORT.as_bytes()));
}
