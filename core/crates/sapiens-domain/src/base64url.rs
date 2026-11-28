// SPDX-License-Identifier: AGPL-3.0-only
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const BYTES_PER_GROUP: usize = 3;
const SYMBOLS_PER_GROUP: usize = 4;
const BITS_PER_SYMBOL: usize = 6;
const BITS_PER_GROUP: usize = 24;

pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(BYTES_PER_GROUP) * SYMBOLS_PER_GROUP);
    for chunk in bytes.chunks(BYTES_PER_GROUP) {
        let group = left_aligned(chunk.iter().map(|byte| u32::from(*byte)), 8);
        for place in 0..=chunk.len() {
            let sextet = (group >> (BITS_PER_GROUP - BITS_PER_SYMBOL * (place + 1))) & 0b11_1111;
            text.push(char::from(ALPHABET[sextet as usize]));
        }
    }
    text
}

pub fn decode(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / SYMBOLS_PER_GROUP * BYTES_PER_GROUP + 2);
    for chunk in text.as_bytes().chunks(SYMBOLS_PER_GROUP) {
        let sextets: Vec<u32> = chunk.iter().map(|symbol| value_of(*symbol)).collect::<Option<_>>()?;
        let byte_count = chunk.len().checked_sub(1).filter(|count| *count > 0)?;
        let group = left_aligned(sextets.into_iter(), BITS_PER_SYMBOL);
        let unused_bits = BITS_PER_GROUP - 8 * byte_count;
        if group & ((1 << unused_bits) - 1) != 0 {
            return None;
        }
        bytes.extend((0..byte_count).map(|place| (group >> (BITS_PER_GROUP - 8 * (place + 1))) as u8));
    }
    Some(bytes)
}

fn left_aligned(parts: impl ExactSizeIterator<Item = u32>, bits_per_part: usize) -> u32 {
    let unfilled_bits = BITS_PER_GROUP - bits_per_part * parts.len();
    parts.fold(0, |group, part| (group << bits_per_part) | part) << unfilled_bits
}

fn value_of(symbol: u8) -> Option<u32> {
    let value = match symbol {
        b'A'..=b'Z' => symbol - b'A',
        b'a'..=b'z' => symbol - b'a' + 26,
        b'0'..=b'9' => symbol - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_the_standard_test_vectors_without_padding() {
        assert_eq!(encode(b""), "");
        assert_eq!(encode(b"f"), "Zg");
        assert_eq!(encode(b"fo"), "Zm8");
        assert_eq!(encode(b"foo"), "Zm9v");
        assert_eq!(encode(b"foob"), "Zm9vYg");
        assert_eq!(encode(b"fooba"), "Zm9vYmE");
        assert_eq!(encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn uses_the_url_safe_symbols_for_the_last_two_values() {
        assert_eq!(encode(&[0xfb, 0xff]), "-_8");
        assert_eq!(encode(&[0xff, 0xff, 0xfe]), "___-");
        assert_eq!(decode("-_8"), Some(vec![0xfb, 0xff]));
    }

    #[test]
    fn decodes_what_it_encodes_at_every_length() {
        let bytes: Vec<u8> = (0..=255).collect();
        for length in 0..bytes.len() {
            assert_eq!(decode(&encode(&bytes[..length])).as_deref(), Some(&bytes[..length]));
        }
    }

    #[test]
    fn refuses_padding_and_symbols_from_the_other_alphabet() {
        assert_eq!(decode("Zg=="), None);
        assert_eq!(decode("+/8"), None);
        assert_eq!(decode("Zm 9v"), None);
        assert_eq!(decode("Zm9v\n"), None);
    }

    #[test]
    fn refuses_a_length_no_encoder_produces() {
        assert_eq!(decode("Z"), None);
        assert_eq!(decode("Zm9vY"), None);
    }

    #[test]
    fn refuses_a_last_symbol_with_bits_no_encoder_sets() {
        assert_eq!(decode("Zg"), Some(b"f".to_vec()));
        assert_eq!(decode("Zh"), None);
        assert_eq!(decode("Zm8"), Some(b"fo".to_vec()));
        assert_eq!(decode("Zm9"), None);
    }
}
