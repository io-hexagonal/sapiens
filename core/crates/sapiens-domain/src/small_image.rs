// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use crate::base64;

const DATA_URL_START: &str = "data:";
const BASE64_MARKER: &str = ";base64,";
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const RIFF_SIGNATURE: &[u8] = b"RIFF";
const WEBP_SIGNATURE: &[u8] = b"WEBP";
const PLACE_OF_THE_WEBP_SIGNATURE: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImageType {
    Png,
    Webp,
}

impl ImageType {
    fn media_type(self) -> &'static str {
        match self {
            ImageType::Png => "image/png",
            ImageType::Webp => "image/webp",
        }
    }

    fn is_signature_found_in(self, bytes: &[u8]) -> bool {
        match self {
            ImageType::Png => bytes.starts_with(PNG_SIGNATURE),
            ImageType::Webp => {
                bytes.starts_with(RIFF_SIGNATURE)
                    && bytes.get(PLACE_OF_THE_WEBP_SIGNATURE..).is_some_and(|rest| rest.starts_with(WEBP_SIGNATURE))
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SmallImageRule {
    pub(crate) what: &'static str,
    pub(crate) types: &'static [ImageType],
    pub(crate) most_bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmallImageProblem {
    NotADataUrl,
    MediaType,
    Base64,
    TooLarge,
    NotTheImageItNames,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidSmallImage {
    rule: &'static SmallImageRule,
    pub problem: SmallImageProblem,
}

impl fmt::Display for InvalidSmallImage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let SmallImageRule { what, types, most_bytes } = self.rule;
        match self.problem {
            SmallImageProblem::NotADataUrl => write!(formatter, "{what} must be a data: URL written in base64"),
            SmallImageProblem::MediaType => {
                let media_types: Vec<&str> = types.iter().map(|kind| kind.media_type()).collect();
                write!(formatter, "{what} must be an {} image", media_types.join(" or an "))
            }
            SmallImageProblem::Base64 => write!(formatter, "{what} must hold base64 with its padding and nothing else"),
            SmallImageProblem::TooLarge => write!(formatter, "{what} must be at most {most_bytes} bytes"),
            SmallImageProblem::NotTheImageItNames => {
                write!(formatter, "{what} does not hold the kind of image it names")
            }
        }
    }
}

impl SmallImageRule {
    pub(crate) fn check(&'static self, text: &str) -> Result<(), InvalidSmallImage> {
        let refused = |problem| InvalidSmallImage { rule: self, problem };
        let (media_type, encoded) = text
            .strip_prefix(DATA_URL_START)
            .and_then(|rest| rest.split_once(BASE64_MARKER))
            .ok_or(refused(SmallImageProblem::NotADataUrl))?;
        let image_type = self
            .types
            .iter()
            .find(|kind| kind.media_type() == media_type)
            .ok_or(refused(SmallImageProblem::MediaType))?;
        let bytes = base64::decode(encoded).ok_or(refused(SmallImageProblem::Base64))?;
        if bytes.len() > self.most_bytes {
            return Err(refused(SmallImageProblem::TooLarge));
        }
        if !image_type.is_signature_found_in(&bytes) {
            return Err(refused(SmallImageProblem::NotTheImageItNames));
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod examples {
    pub(crate) const PNG_OF_ONE_PIXEL: &str =
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP4z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==";
    pub(crate) const WEBP_OF_ONE_PIXEL: &str = "UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==";

    pub(crate) fn png_of_byte_count(count: usize) -> String {
        let mut bytes = super::PNG_SIGNATURE.to_vec();
        bytes.resize(count, 0);
        let unpadded = crate::base64url::encode(&bytes).replace('-', "+").replace('_', "/");
        let padding = "=".repeat((4 - unpadded.len() % 4) % 4);
        format!("data:image/png;base64,{unpadded}{padding}")
    }
}

#[cfg(test)]
mod tests {
    use super::examples::{png_of_byte_count, PNG_OF_ONE_PIXEL, WEBP_OF_ONE_PIXEL};
    use super::*;

    const MOST_BYTES_OF_THE_PICTURE: usize = 100;
    static PICTURE: SmallImageRule = SmallImageRule {
        what: "picture",
        types: &[ImageType::Png, ImageType::Webp],
        most_bytes: MOST_BYTES_OF_THE_PICTURE,
    };
    static STAMP: SmallImageRule = SmallImageRule { what: "stamp", types: &[ImageType::Png], most_bytes: 100 };

    fn problem_of(rule: &'static SmallImageRule, text: &str) -> Option<SmallImageProblem> {
        rule.check(text).err().map(|invalid| invalid.problem)
    }

    #[test]
    fn an_image_of_a_type_the_rule_allows_written_as_a_data_url_passes() {
        assert_eq!(problem_of(&PICTURE, &format!("data:image/png;base64,{PNG_OF_ONE_PIXEL}")), None);
        assert_eq!(problem_of(&PICTURE, &format!("data:image/webp;base64,{WEBP_OF_ONE_PIXEL}")), None);
    }

    #[test]
    fn anything_but_a_data_url_in_base64_is_refused() {
        for text in ["", "https://example.org/logo.png", &format!("data:image/png,{PNG_OF_ONE_PIXEL}")] {
            assert_eq!(problem_of(&PICTURE, text), Some(SmallImageProblem::NotADataUrl), "{text}");
        }
        let with_a_space_in_front = format!(" data:image/png;base64,{PNG_OF_ONE_PIXEL}");
        assert_eq!(problem_of(&PICTURE, &with_a_space_in_front), Some(SmallImageProblem::NotADataUrl));
    }

    #[test]
    fn only_the_types_of_the_rule_are_allowed_and_written_exactly() {
        for media_type in
            ["image/svg+xml", "image/jpeg", "image/gif", "text/html", "IMAGE/PNG", "image/png;charset=utf-8", ""]
        {
            let text = format!("data:{media_type};base64,{PNG_OF_ONE_PIXEL}");
            assert_eq!(problem_of(&PICTURE, &text), Some(SmallImageProblem::MediaType), "{media_type}");
        }
        let webp = format!("data:image/webp;base64,{WEBP_OF_ONE_PIXEL}");
        assert_eq!(problem_of(&STAMP, &webp), Some(SmallImageProblem::MediaType));
    }

    #[test]
    fn broken_base64_is_refused() {
        for encoded in ["iVBORw0KGgo", "iVBORw0K Ggo=", "iVBORw0KGgo-_==", "%%%%"] {
            let text = format!("data:image/png;base64,{encoded}");
            assert_eq!(problem_of(&PICTURE, &text), Some(SmallImageProblem::Base64), "{encoded}");
        }
    }

    #[test]
    fn an_image_may_be_up_to_the_most_bytes_of_its_rule_and_not_one_more() {
        assert_eq!(problem_of(&PICTURE, &png_of_byte_count(MOST_BYTES_OF_THE_PICTURE)), None);
        let one_more = png_of_byte_count(MOST_BYTES_OF_THE_PICTURE + 1);
        assert_eq!(problem_of(&PICTURE, &one_more), Some(SmallImageProblem::TooLarge));
    }

    #[test]
    fn the_bytes_must_be_the_image_the_media_type_names() {
        let refused = Some(SmallImageProblem::NotTheImageItNames);
        assert_eq!(problem_of(&PICTURE, &format!("data:image/webp;base64,{PNG_OF_ONE_PIXEL}")), refused);
        assert_eq!(problem_of(&PICTURE, &format!("data:image/png;base64,{WEBP_OF_ONE_PIXEL}")), refused);
        assert_eq!(problem_of(&PICTURE, "data:image/png;base64,"), refused);
        assert_eq!(problem_of(&PICTURE, "data:image/webp;base64,UklGRg=="), refused);
    }

    #[test]
    fn a_refusal_names_what_the_image_is_and_what_its_rule_allows() {
        let said = |rule: &'static SmallImageRule, text: &str| rule.check(text).unwrap_err().to_string();
        assert_eq!(
            said(&PICTURE, "data:image/gif;base64,R0lGODlh"),
            "picture must be an image/png or an image/webp image"
        );
        assert_eq!(said(&STAMP, "data:image/gif;base64,R0lGODlh"), "stamp must be an image/png image");
        assert_eq!(said(&STAMP, &png_of_byte_count(101)), "stamp must be at most 100 bytes");
    }
}
