// SPDX-License-Identifier: AGPL-3.0-only
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ObservationLevel {
    Standard,
    Full,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wire_names_are_those_of_the_format() {
        assert_eq!(serde_json::to_string(&ObservationLevel::Standard).unwrap(), "\"standard\"");
        assert_eq!(serde_json::to_string(&ObservationLevel::Full).unwrap(), "\"full\"");
        assert!(serde_json::from_str::<ObservationLevel>("\"everything\"").is_err());
    }
}
