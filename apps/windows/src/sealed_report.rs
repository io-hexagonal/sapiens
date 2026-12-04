// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use hkdf::Hkdf;
use p256::ecdh::EphemeralSecret;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::elliptic_curve::Generate;
use p256::PublicKey;
use sapiens_domain::Invitation;
use sha2::Sha256;

pub const MARKER_OF_A_SEALED_REPORT: &[u8] = b"SAPIENS";
pub const VERSION_OF_THE_SEAL: u8 = 2;
pub const BYTE_COUNT_OF_A_BUCKET: usize = 16_384;
pub const BYTE_COUNT_OF_THE_STATED_LENGTH: usize = 4;
pub const BYTE_COUNT_OF_THE_KEY: usize = 32;
pub const BYTE_COUNT_OF_THE_NONCE: usize = 12;

const PACKING_LEVEL: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealRefusal {
    ReportKeyIsNoPointOnTheCurve,
    ReportIsTooLongToState,
    CouldNotBeSealed,
}

impl fmt::Display for SealRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            SealRefusal::ReportKeyIsNoPointOnTheCurve => "report key is no point on the curve",
            SealRefusal::ReportIsTooLongToState => "report too long for its length to be stated",
            SealRefusal::CouldNotBeSealed => "not sealed",
        })
    }
}

impl std::error::Error for SealRefusal {}

#[derive(Debug, Clone)]
pub struct ReportSealer<'invitation> {
    invitation: &'invitation Invitation,
    report_key: PublicKey,
}

impl<'invitation> ReportSealer<'invitation> {
    /// # Errors
    /// Refuses an invitation whose report key is no point on the curve.
    pub fn of(invitation: &'invitation Invitation) -> Result<Self, SealRefusal> {
        let report_key = PublicKey::from_sec1_bytes(invitation.report_key().bytes())
            .map_err(|_| SealRefusal::ReportKeyIsNoPointOnTheCurve)?;
        Ok(ReportSealer { invitation, report_key })
    }

    /// # Errors
    /// Refuses a report that could not be sealed.
    pub fn seal(&self, report_as_the_core_wrote_it: &[u8]) -> Result<Vec<u8>, SealRefusal> {
        let ephemeral = EphemeralSecret::generate();
        let ephemeral_point = ephemeral.public_key().to_sec1_point(false);
        let header = [MARKER_OF_A_SEALED_REPORT, &[VERSION_OF_THE_SEAL], &self.invitation.id_bytes()].concat();
        let clear_part = [&header, ephemeral_point.as_bytes()].concat();
        let salt = [ephemeral_point.as_bytes(), self.invitation.report_key().bytes()].concat();

        let secret = ephemeral.diffie_hellman(&self.report_key);
        let mut key_and_nonce = [0u8; BYTE_COUNT_OF_THE_KEY + BYTE_COUNT_OF_THE_NONCE];
        Hkdf::<Sha256>::new(Some(&salt), secret.raw_secret_bytes())
            .expand(&header, &mut key_and_nonce)
            .map_err(|_| SealRefusal::CouldNotBeSealed)?;
        let (key, nonce) = key_and_nonce.split_at(BYTE_COUNT_OF_THE_KEY);

        let packed = miniz_oxide::deflate::compress_to_vec(report_as_the_core_wrote_it, PACKING_LEVEL);
        let padded = padded(&packed).ok_or(SealRefusal::ReportIsTooLongToState)?;
        let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| SealRefusal::CouldNotBeSealed)?;
        let nonce = Nonce::try_from(nonce).map_err(|_| SealRefusal::CouldNotBeSealed)?;
        let encrypted_and_tag = cipher
            .encrypt(&nonce, Payload { msg: &padded, aad: &clear_part })
            .map_err(|_| SealRefusal::CouldNotBeSealed)?;
        Ok([clear_part, encrypted_and_tag].concat())
    }
}

/// # Errors
/// Refuses an invitation whose report key is no point on the curve, and a report that could not be sealed.
pub fn seal(report_as_the_core_wrote_it: &[u8], invitation: &Invitation) -> Result<Vec<u8>, SealRefusal> {
    ReportSealer::of(invitation)?.seal(report_as_the_core_wrote_it)
}

fn padded(packed: &[u8]) -> Option<Vec<u8>> {
    let stated_length = u32::try_from(packed.len()).ok()?.to_be_bytes();
    let mut padded = [&stated_length[..], packed].concat();
    padded.resize(padded.len().div_ceil(BYTE_COUNT_OF_A_BUCKET) * BYTE_COUNT_OF_A_BUCKET, 0);
    Some(padded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packed_report_is_padded_to_whole_buckets_with_its_length_in_front() {
        let padded_report = padded(&[7, 8, 9]).unwrap();
        assert_eq!(padded_report.len(), BYTE_COUNT_OF_A_BUCKET);
        assert_eq!(padded_report[..7], [0, 0, 0, 3, 7, 8, 9]);
        assert!(padded_report[7..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn a_packed_report_that_fills_a_bucket_exactly_gets_no_padding_and_one_byte_more_gets_a_second_bucket() {
        let fills_one_bucket = vec![1u8; BYTE_COUNT_OF_A_BUCKET - BYTE_COUNT_OF_THE_STATED_LENGTH];
        assert_eq!(padded(&fills_one_bucket).unwrap().len(), BYTE_COUNT_OF_A_BUCKET);
        let one_byte_more = vec![1u8; BYTE_COUNT_OF_A_BUCKET - BYTE_COUNT_OF_THE_STATED_LENGTH + 1];
        assert_eq!(padded(&one_byte_more).unwrap().len(), 2 * BYTE_COUNT_OF_A_BUCKET);
    }
}
