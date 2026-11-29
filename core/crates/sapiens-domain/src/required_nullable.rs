// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub(crate) fn required_nullable<'de, Reader, Value>(reader: Reader) -> Result<Option<Value>, Reader::Error>
where
    Reader: Deserializer<'de>,
    Value: Deserialize<'de>,
{
    Option::<Value>::deserialize(reader)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum FieldOfALaterVersion<Value> {
    #[default]
    LeftOut,
    Stated(Option<Value>),
}

impl<Value> FieldOfALaterVersion<Value> {
    pub(crate) fn is_left_out(&self) -> bool {
        matches!(self, FieldOfALaterVersion::LeftOut)
    }

    pub(crate) fn into_value(self) -> Option<Value> {
        match self {
            FieldOfALaterVersion::LeftOut => None,
            FieldOfALaterVersion::Stated(value) => value,
        }
    }
}

impl<'de, Value: Deserialize<'de>> Deserialize<'de> for FieldOfALaterVersion<Value> {
    fn deserialize<Reader: Deserializer<'de>>(reader: Reader) -> Result<Self, Reader::Error> {
        Option::<Value>::deserialize(reader).map(FieldOfALaterVersion::Stated)
    }
}

impl<Value: Serialize> Serialize for FieldOfALaterVersion<Value> {
    fn serialize<Writer: Serializer>(&self, writer: Writer) -> Result<Writer::Ok, Writer::Error> {
        match self {
            FieldOfALaterVersion::LeftOut => writer.serialize_none(),
            FieldOfALaterVersion::Stated(value) => value.serialize(writer),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Deserialize)]
    struct Holder {
        #[serde(deserialize_with = "super::required_nullable")]
        held: Option<u8>,
    }

    #[derive(Debug, PartialEq, Deserialize, serde::Serialize)]
    struct HolderOfAFieldOfALaterVersion {
        #[serde(default, skip_serializing_if = "super::FieldOfALaterVersion::is_left_out")]
        held: super::FieldOfALaterVersion<u8>,
    }

    #[test]
    fn a_field_of_a_later_version_is_told_apart_when_left_out_null_or_a_value_and_written_back_as_it_was() {
        use super::FieldOfALaterVersion::{LeftOut, Stated};
        for (json, held) in [("{}", LeftOut), (r#"{"held":null}"#, Stated(None)), (r#"{"held":3}"#, Stated(Some(3)))] {
            let holder = serde_json::from_str::<HolderOfAFieldOfALaterVersion>(json).unwrap();
            assert_eq!(holder.held, held);
            assert_eq!(serde_json::to_string(&holder).unwrap(), json);
        }
        assert_eq!(Stated(Some(3)).into_value(), Some(3));
        assert_eq!(Stated::<u8>(None).into_value(), None);
        assert_eq!(LeftOut::<u8>.into_value(), None);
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
