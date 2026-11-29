// SPDX-License-Identifier: AGPL-3.0-only
use serde::ser::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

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
            FieldOfALaterVersion::LeftOut => Err(Writer::Error::custom(
                "a field of a later version that is left out is skipped, never written: its holder needs \
                 skip_serializing_if = \"FieldOfALaterVersion::is_left_out\"",
            )),
            FieldOfALaterVersion::Stated(value) => value.serialize(writer),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::FieldOfALaterVersion::{self, LeftOut, Stated};

    #[derive(Debug, PartialEq, Deserialize, Serialize)]
    struct Holder {
        #[serde(default, skip_serializing_if = "FieldOfALaterVersion::is_left_out")]
        held: FieldOfALaterVersion<u8>,
    }

    #[derive(Serialize)]
    struct HolderThatWritesEveryField {
        held: FieldOfALaterVersion<u8>,
    }

    #[test]
    fn a_field_of_a_later_version_is_told_apart_when_left_out_null_or_a_value_and_written_back_as_it_was() {
        for (json, held) in [("{}", LeftOut), (r#"{"held":null}"#, Stated(None)), (r#"{"held":3}"#, Stated(Some(3)))] {
            let holder = serde_json::from_str::<Holder>(json).unwrap();
            assert_eq!(holder.held, held);
            assert_eq!(serde_json::to_string(&holder).unwrap(), json);
        }
        assert_eq!(Stated(Some(3)).into_value(), Some(3));
        assert_eq!(Stated::<u8>(None).into_value(), None);
        assert_eq!(LeftOut::<u8>.into_value(), None);
    }

    #[test]
    fn a_field_of_a_later_version_that_is_left_out_is_never_written_as_a_null() {
        let refusal = serde_json::to_string(&HolderThatWritesEveryField { held: LeftOut }).unwrap_err();
        assert!(refusal.to_string().contains("skipped, never written"), "{refusal}");
        assert_eq!(
            serde_json::to_string(&HolderThatWritesEveryField { held: Stated(None) }).unwrap(),
            r#"{"held":null}"#
        );
    }
}
