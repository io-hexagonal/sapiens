// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::small_image::{ImageType, InvalidSmallImage, SmallImageRule};

pub const MOST_LOGO_BYTES: usize = 768;

static RULE_OF_A_LOGO: SmallImageRule =
    SmallImageRule { what: "logo", types: &[ImageType::Png, ImageType::Webp], most_bytes: MOST_LOGO_BYTES };

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Logo(String);

impl Logo {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Logo {
    type Error = InvalidSmallImage;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        RULE_OF_A_LOGO.check(&text)?;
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
    use crate::small_image::examples::{png_of_byte_count, PNG_OF_ONE_PIXEL, WEBP_OF_ONE_PIXEL};
    use crate::small_image::SmallImageProblem;

    fn problem_of(text: &str) -> Option<SmallImageProblem> {
        Logo::try_from(text.to_string()).err().map(|invalid| invalid.problem)
    }

    #[test]
    fn a_png_or_a_webp_written_as_a_data_url_is_kept_as_written() {
        let png = format!("data:image/png;base64,{PNG_OF_ONE_PIXEL}");
        assert_eq!(Logo::try_from(png.clone()).unwrap().as_str(), png);
        assert_eq!(problem_of(&format!("data:image/webp;base64,{WEBP_OF_ONE_PIXEL}")), None);
    }

    #[test]
    fn only_a_png_or_a_webp_is_a_logo() {
        assert_eq!(problem_of("data:image/gif;base64,R0lGODlh"), Some(SmallImageProblem::MediaType));
        assert_eq!(problem_of("https://example.org/logo.png"), Some(SmallImageProblem::NotADataUrl));
    }

    #[test]
    fn a_logo_may_be_up_to_the_most_bytes_and_not_one_more() {
        assert_eq!(problem_of(&png_of_byte_count(MOST_LOGO_BYTES)), None);
        assert_eq!(problem_of(&png_of_byte_count(MOST_LOGO_BYTES + 1)), Some(SmallImageProblem::TooLarge));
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
