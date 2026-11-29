// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Deserializer};

/// # Errors
/// Refuses what is neither a value nor a null.
pub fn required_nullable<'de, Reader, Value>(reader: Reader) -> Result<Option<Value>, Reader::Error>
where
    Reader: Deserializer<'de>,
    Value: Deserialize<'de>,
{
    Option::<Value>::deserialize(reader)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Deserialize)]
    struct Holder {
        #[serde(deserialize_with = "super::required_nullable")]
        held: Option<u8>,
    }

    #[test]
    fn a_value_and_a_null_are_both_read() {
        assert_eq!(serde_json::from_str::<Holder>(r#"{"held": 3}"#).unwrap(), Holder { held: Some(3) });
        assert_eq!(serde_json::from_str::<Holder>(r#"{"held": null}"#).unwrap(), Holder { held: None });
    }

    #[test]
    fn a_missing_key_is_refused_and_not_read_as_null() {
        let refusal = serde_json::from_str::<Holder>("{}").unwrap_err();
        assert!(refusal.to_string().contains("missing field `held`"), "{refusal}");
    }
}
