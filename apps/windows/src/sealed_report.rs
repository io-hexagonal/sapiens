// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use p256::ecdh::EphemeralSecret;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::elliptic_curve::Generate;
use p256::PublicKey;
use sapiens_domain::{base64url, Invitation};
use sha2::Sha256;

pub const MARKER: &[u8] = b"SAPIENS";
pub const VERSION: u8 = 2;
pub const BYTES_IN_A_BUCKET: usize = 16_384;
pub const BYTES_OF_THE_STATED_LENGTH: usize = 4;
pub const BYTES_OF_AN_INVITATION_ID: usize = 16;
pub const BYTES_OF_THE_KEY: usize = 32;
pub const BYTES_OF_THE_NONCE: usize = 12;

const PACKING_LEVEL: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealRefusal {
    IdIsNotSixteenBytes,
    ReportKeyIsNoPointOnTheCurve,
    ReportIsTooLongToState,
    CouldNotBeSealed,
}

impl fmt::Display for SealRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            SealRefusal::IdIsNotSixteenBytes => {
                "The invitation's id is not 16 bytes, so its report cannot be sealed under it."
            }
            SealRefusal::ReportKeyIsNoPointOnTheCurve => {
                "The invitation's report key is not a point on the curve, so no report can be sealed to it."
            }
            SealRefusal::ReportIsTooLongToState => "The report is too long for its length to be stated in the seal.",
            SealRefusal::CouldNotBeSealed => "The report could not be sealed.",
        })
    }
}

impl std::error::Error for SealRefusal {}

/// # Errors
/// Refuses an invitation whose id is not 16 bytes or whose report key is no point on the curve, and a report that
/// could not be sealed.
pub fn seal(report_as_the_core_wrote_it: &[u8], invitation: &Invitation) -> Result<Vec<u8>, SealRefusal> {
    let id = base64url::decode(invitation.id())
        .filter(|id| id.len() == BYTES_OF_AN_INVITATION_ID)
        .ok_or(SealRefusal::IdIsNotSixteenBytes)?;
    let report_key_bytes =
        base64url::decode(invitation.report_key().as_str()).ok_or(SealRefusal::ReportKeyIsNoPointOnTheCurve)?;
    let report_key =
        PublicKey::from_sec1_bytes(&report_key_bytes).map_err(|_| SealRefusal::ReportKeyIsNoPointOnTheCurve)?;

    let ephemeral = EphemeralSecret::generate();
    let ephemeral_point = ephemeral.public_key().to_sec1_point(false);
    let header = [MARKER, &[VERSION], &id].concat();
    let clear_part = [&header, ephemeral_point.as_bytes()].concat();
    let salt = [ephemeral_point.as_bytes(), &report_key_bytes].concat();

    let secret = ephemeral.diffie_hellman(&report_key);
    let mut key_and_nonce = [0u8; BYTES_OF_THE_KEY + BYTES_OF_THE_NONCE];
    Hkdf::<Sha256>::new(Some(&salt), secret.raw_secret_bytes())
        .expand(&header, &mut key_and_nonce)
        .map_err(|_| SealRefusal::CouldNotBeSealed)?;
    let (key, nonce) = key_and_nonce.split_at(BYTES_OF_THE_KEY);

    let packed = miniz_oxide::deflate::compress_to_vec(report_as_the_core_wrote_it, PACKING_LEVEL);
    let padded = padded(&packed).ok_or(SealRefusal::ReportIsTooLongToState)?;
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| SealRefusal::CouldNotBeSealed)?;
    let nonce = Nonce::try_from(nonce).map_err(|_| SealRefusal::CouldNotBeSealed)?;
    let encrypted_and_tag = cipher
        .encrypt(&nonce, Payload { msg: &padded, aad: &clear_part })
        .map_err(|_| SealRefusal::CouldNotBeSealed)?;
    Ok([clear_part, encrypted_and_tag].concat())
}

fn padded(packed: &[u8]) -> Option<Vec<u8>> {
    let stated_length = u32::try_from(packed.len()).ok()?.to_be_bytes();
    let mut padded = [&stated_length[..], packed].concat();
    padded.resize(padded.len().div_ceil(BYTES_IN_A_BUCKET) * BYTES_IN_A_BUCKET, 0);
    Some(padded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_report_is_padded_to_whole_buckets_with_its_length_in_front() {
        let padded_report = padded(&[7, 8, 9]).unwrap();
        assert_eq!(padded_report.len(), BYTES_IN_A_BUCKET);
        assert_eq!(padded_report[..7], [0, 0, 0, 3, 7, 8, 9]);
        assert!(padded_report[7..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn a_packed_report_that_fills_a_bucket_exactly_gets_no_padding_and_one_byte_more_gets_a_second_bucket() {
        let fills_one_bucket = vec![1u8; BYTES_IN_A_BUCKET - BYTES_OF_THE_STATED_LENGTH];
        assert_eq!(padded(&fills_one_bucket).unwrap().len(), BYTES_IN_A_BUCKET);
        let one_byte_more = vec![1u8; BYTES_IN_A_BUCKET - BYTES_OF_THE_STATED_LENGTH + 1];
        assert_eq!(padded(&one_byte_more).unwrap().len(), 2 * BYTES_IN_A_BUCKET);
    }
}
