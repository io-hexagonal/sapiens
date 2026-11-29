// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::base64url;

const BYTE_COUNT_OF_AN_UNCOMPRESSED_POINT: usize = 65;
const FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT: u8 = 0x04;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ReportKey {
    as_written: String,
    bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAReportKey;

impl fmt::Display for NotAReportKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "reportKey must be the {BYTE_COUNT_OF_AN_UNCOMPRESSED_POINT} bytes of an uncompressed P-256 point as base64url without padding"
        )
    }
}

impl ReportKey {
    pub fn as_str(&self) -> &str {
        &self.as_written
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl TryFrom<String> for ReportKey {
    type Error = NotAReportKey;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        base64url::decode(&text)
            .filter(|bytes| {
                bytes.len() == BYTE_COUNT_OF_AN_UNCOMPRESSED_POINT && bytes[0] == FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT
            })
            .map(|bytes| ReportKey { as_written: text, bytes })
            .ok_or(NotAReportKey)
    }
}

impl From<ReportKey> for String {
    fn from(key: ReportKey) -> String {
        key.as_written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_of(bytes: &[u8]) -> Result<ReportKey, NotAReportKey> {
        ReportKey::try_from(base64url::encode(bytes))
    }

    fn uncompressed_point() -> Vec<u8> {
        let mut bytes = vec![7; BYTE_COUNT_OF_AN_UNCOMPRESSED_POINT];
        bytes[0] = FIRST_BYTE_OF_AN_UNCOMPRESSED_POINT;
        bytes
    }

    #[test]
    fn sixty_five_bytes_that_start_as_an_uncompressed_point_are_a_key_kept_as_written() {
        let text = base64url::encode(&uncompressed_point());
        assert_eq!(text.len(), 87);
        let key = ReportKey::try_from(text.clone()).unwrap();
        assert_eq!(key.as_str(), text);
        assert_eq!(key.bytes(), uncompressed_point());
    }

    #[test]
    fn a_key_of_another_length_is_refused() {
        assert!(key_of(&uncompressed_point()[..64]).is_err());
        assert!(key_of(&[uncompressed_point(), vec![7]].concat()).is_err());
        assert!(key_of(&[]).is_err());
    }

    #[test]
    fn a_key_that_does_not_start_as_an_uncompressed_point_is_refused() {
        for first_byte in [0x00, 0x02, 0x03, 0x05] {
            let mut bytes = uncompressed_point();
            bytes[0] = first_byte;
            assert!(key_of(&bytes).is_err(), "{first_byte}");
        }
    }

    #[test]
    fn a_key_written_with_padding_or_in_the_other_alphabet_is_refused() {
        let text = base64url::encode(&uncompressed_point());
        assert!(ReportKey::try_from(format!("{text}=")).is_err());
        assert!(ReportKey::try_from(text.replacen('B', "+", 1)).is_err());
    }

    #[test]
    fn a_key_is_read_and_written_as_a_json_string() {
        let json = format!("\"{}\"", base64url::encode(&uncompressed_point()));
        let read: ReportKey = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&read).unwrap(), json);
        let refusal = serde_json::from_str::<ReportKey>("\"BAcH\"").unwrap_err();
        assert!(refusal.to_string().contains("reportKey must be the 65 bytes"), "{refusal}");
    }
}
