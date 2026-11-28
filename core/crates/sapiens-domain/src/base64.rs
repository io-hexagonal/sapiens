// SPDX-License-Identifier: AGPL-3.0-only
use crate::base64url;

const SYMBOLS_PER_GROUP: usize = 4;
const PADDING: char = '=';

pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(SYMBOLS_PER_GROUP) {
        return None;
    }
    let unpadded = text.strip_suffix("==").or_else(|| text.strip_suffix(PADDING)).unwrap_or(text);
    if unpadded.contains([PADDING, '-', '_']) {
        return None;
    }
    base64url::decode(&unpadded.replace('+', "-").replace('/', "_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_standard_test_vectors_with_their_padding() {
        assert_eq!(decode(""), Some(Vec::new()));
        assert_eq!(decode("Zg=="), Some(b"f".to_vec()));
        assert_eq!(decode("Zm8="), Some(b"fo".to_vec()));
        assert_eq!(decode("Zm9v"), Some(b"foo".to_vec()));
        assert_eq!(decode("Zm9vYmE="), Some(b"fooba".to_vec()));
    }

    #[test]
    fn uses_the_standard_symbols_for_the_last_two_values() {
        assert_eq!(decode("+/8="), Some(vec![0xfb, 0xff]));
        assert_eq!(decode("-_8="), None);
    }

    #[test]
    fn refuses_missing_extra_or_misplaced_padding() {
        assert_eq!(decode("Zg"), None);
        assert_eq!(decode("Zg="), None);
        assert_eq!(decode("Zg==="), None);
        assert_eq!(decode("Zm9v===="), None);
        assert_eq!(decode("Z=g="), None);
        assert_eq!(decode("===="), None);
    }

    #[test]
    fn refuses_spaces_line_breaks_and_bits_no_encoder_sets() {
        assert_eq!(decode("Zm 9vYg="), None);
        assert_eq!(decode("Zm9\nZm9v"), None);
        assert_eq!(decode("Zh=="), None);
    }
}
