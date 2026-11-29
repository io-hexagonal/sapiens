// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

use crate::small_image::{ImageType, InvalidSmallImage, SmallImageRule};

pub const MOST_ICON_BYTES: usize = 8192;

static RULE_OF_AN_ICON: SmallImageRule =
    SmallImageRule { what: "icon", types: &[ImageType::Png], most_bytes: MOST_ICON_BYTES };

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Icon(String);

impl Icon {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Icon {
    type Error = InvalidSmallImage;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        RULE_OF_AN_ICON.check(&text)?;
        Ok(Icon(text))
    }
}

impl From<Icon> for String {
    fn from(icon: Icon) -> String {
        icon.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::small_image::examples::{png_of_byte_count, PNG_OF_ONE_PIXEL, WEBP_OF_ONE_PIXEL};
    use crate::small_image::SmallImageProblem;

    fn problem_of(text: &str) -> Option<SmallImageProblem> {
        Icon::try_from(text.to_string()).err().map(|invalid| invalid.problem)
    }

    #[test]
    fn a_png_written_as_a_data_url_is_kept_as_written() {
        let png = format!("data:image/png;base64,{PNG_OF_ONE_PIXEL}");
        assert_eq!(Icon::try_from(png.clone()).unwrap().as_str(), png);
    }

    #[test]
    fn only_a_png_is_an_icon() {
        assert_eq!(
            problem_of(&format!("data:image/webp;base64,{WEBP_OF_ONE_PIXEL}")),
            Some(SmallImageProblem::MediaType)
        );
        assert_eq!(problem_of("data:image/gif;base64,R0lGODlh"), Some(SmallImageProblem::MediaType));
    }

    #[test]
    fn an_icon_may_be_up_to_the_most_bytes_and_not_one_more() {
        assert_eq!(problem_of(&png_of_byte_count(MOST_ICON_BYTES)), None);
        assert_eq!(problem_of(&png_of_byte_count(MOST_ICON_BYTES + 1)), Some(SmallImageProblem::TooLarge));
    }

    #[test]
    fn an_icon_is_read_and_written_as_a_json_string() {
        let json = format!("\"data:image/png;base64,{PNG_OF_ONE_PIXEL}\"");
        let read: Icon = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&read).unwrap(), json);
        let refusal = serde_json::from_str::<Icon>("\"data:image/png;base64,iVBORw0KGgo\"").unwrap_err();
        assert!(refusal.to_string().contains("icon must hold base64 with its padding"), "{refusal}");
    }
}
