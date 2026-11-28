// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::base64;

pub const MOST_LOGO_BYTES: usize = 4096;

const DATA_URL_START: &str = "data:";
const BASE64_MARKER: &str = ";base64,";
const PNG_MEDIA_TYPE: &str = "image/png";
const WEBP_MEDIA_TYPE: &str = "image/webp";
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const RIFF_SIGNATURE: &[u8] = b"RIFF";
const WEBP_SIGNATURE: &[u8] = b"WEBP";
const PLACE_OF_THE_WEBP_SIGNATURE: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Logo(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidLogo {
    NotADataUrl,
    MediaType,
    Base64,
    TooLarge,
    NotTheImageItNames,
}

impl fmt::Display for InvalidLogo {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidLogo::NotADataUrl => write!(formatter, "logo must be a data: URL written in base64"),
            InvalidLogo::MediaType => {
                write!(formatter, "logo must be an {PNG_MEDIA_TYPE} or an {WEBP_MEDIA_TYPE} image")
            }
            InvalidLogo::Base64 => write!(formatter, "logo must hold base64 with its padding and nothing else"),
            InvalidLogo::TooLarge => write!(formatter, "logo must be at most {MOST_LOGO_BYTES} bytes"),
            InvalidLogo::NotTheImageItNames => write!(formatter, "logo does not hold the kind of image it names"),
        }
    }
}

impl Logo {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Logo {
    type Error = InvalidLogo;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let (media_type, encoded) = text
            .strip_prefix(DATA_URL_START)
            .and_then(|rest| rest.split_once(BASE64_MARKER))
            .ok_or(InvalidLogo::NotADataUrl)?;
        let signature_is_found_in: fn(&[u8]) -> bool = match media_type {
            PNG_MEDIA_TYPE => |bytes| bytes.starts_with(PNG_SIGNATURE),
            WEBP_MEDIA_TYPE => |bytes| {
                bytes.starts_with(RIFF_SIGNATURE)
                    && bytes.get(PLACE_OF_THE_WEBP_SIGNATURE..).is_some_and(|rest| rest.starts_with(WEBP_SIGNATURE))
            },
            _ => return Err(InvalidLogo::MediaType),
        };
        let bytes = base64::decode(encoded).ok_or(InvalidLogo::Base64)?;
        if bytes.len() > MOST_LOGO_BYTES {
            return Err(InvalidLogo::TooLarge);
        }
        if !signature_is_found_in(&bytes) {
            return Err(InvalidLogo::NotTheImageItNames);
        }
        Ok(Logo(text))
    }
}

impl From<Logo> for String {
    fn from(logo: Logo) -> String {
        logo.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG_OF_ONE_PIXEL: &str =
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";
    const WEBP_OF_ONE_PIXEL: &str = "UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==";

    fn logo(text: &str) -> Result<Logo, InvalidLogo> {
        Logo::try_from(text.to_string())
    }

    fn padded_base64_of(bytes: &[u8]) -> String {
        let unpadded = crate::base64url::encode(bytes).replace('-', "+").replace('_', "/");
        let padding = "=".repeat((4 - unpadded.len() % 4) % 4);
        unpadded + &padding
    }

    fn png_of_byte_count(count: usize) -> String {
        let mut bytes = PNG_SIGNATURE.to_vec();
        bytes.resize(count, 0);
        format!("data:image/png;base64,{}", padded_base64_of(&bytes))
    }

    #[test]
    fn a_png_or_a_webp_written_as_a_data_url_is_kept_as_written() {
        let png = format!("data:image/png;base64,{PNG_OF_ONE_PIXEL}");
        assert_eq!(logo(&png).unwrap().as_str(), png);
        assert!(logo(&format!("data:image/webp;base64,{WEBP_OF_ONE_PIXEL}")).is_ok());
    }

    #[test]
    fn anything_but_a_data_url_in_base64_is_refused() {
        assert_eq!(logo(""), Err(InvalidLogo::NotADataUrl));
        assert_eq!(logo("https://example.org/logo.png"), Err(InvalidLogo::NotADataUrl));
        assert_eq!(logo(&format!("data:image/png,{PNG_OF_ONE_PIXEL}")), Err(InvalidLogo::NotADataUrl));
        assert_eq!(logo(&format!(" data:image/png;base64,{PNG_OF_ONE_PIXEL}")), Err(InvalidLogo::NotADataUrl));
    }

    #[test]
    fn only_the_two_image_types_are_allowed_and_written_exactly() {
        for media_type in
            ["image/svg+xml", "image/jpeg", "image/gif", "text/html", "IMAGE/PNG", "image/png;charset=utf-8", ""]
        {
            let refused = logo(&format!("data:{media_type};base64,{PNG_OF_ONE_PIXEL}"));
            assert_eq!(refused, Err(InvalidLogo::MediaType), "{media_type}");
        }
    }

    #[test]
    fn broken_base64_is_refused() {
        for encoded in ["iVBORw0KGgo", "iVBORw0K Ggo=", "iVBORw0KGgo-_==", "%%%%"] {
            assert_eq!(logo(&format!("data:image/png;base64,{encoded}")), Err(InvalidLogo::Base64), "{encoded}");
        }
    }

    #[test]
    fn a_logo_may_be_up_to_the_most_bytes_and_not_one_more() {
        assert!(logo(&png_of_byte_count(MOST_LOGO_BYTES)).is_ok());
        assert_eq!(logo(&png_of_byte_count(MOST_LOGO_BYTES + 1)), Err(InvalidLogo::TooLarge));
    }

    #[test]
    fn the_bytes_must_be_the_image_the_media_type_names() {
        assert_eq!(logo(&format!("data:image/webp;base64,{PNG_OF_ONE_PIXEL}")), Err(InvalidLogo::NotTheImageItNames));
        assert_eq!(logo(&format!("data:image/png;base64,{WEBP_OF_ONE_PIXEL}")), Err(InvalidLogo::NotTheImageItNames));
        assert_eq!(logo("data:image/png;base64,"), Err(InvalidLogo::NotTheImageItNames));
        assert_eq!(logo("data:image/webp;base64,UklGRg=="), Err(InvalidLogo::NotTheImageItNames));
    }

    #[test]
    fn a_logo_is_read_and_written_as_a_json_string() {
        let json = format!("\"data:image/png;base64,{PNG_OF_ONE_PIXEL}\"");
        let read: Logo = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&read).unwrap(), json);
        let refusal = serde_json::from_str::<Logo>("\"data:image/gif;base64,R0lGODlh\"").unwrap_err();
        assert!(refusal.to_string().contains("logo must be an image/png or an image/webp image"), "{refusal}");
    }
}
