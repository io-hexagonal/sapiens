// SPDX-License-Identifier: AGPL-3.0-only
use std::fmt;

use serde::{Deserialize, Serialize};

const MOST_CHARACTERS: usize = 254;
const MOST_CHARACTERS_OF_A_LABEL: usize = 63;
const FEWEST_LABELS_OF_A_DOMAIN: usize = 2;
const MARKS_A_NAME_MAY_HOLD: &str = ".!#$%&'*+/=?^_`{|}~-";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EmailAddress(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotAnEmailAddress;

impl fmt::Display for NotAnEmailAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "an email address is a name, an @ and a domain with a dot, in at most {MOST_CHARACTERS} characters"
        )
    }
}

impl EmailAddress {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for EmailAddress {
    type Error = NotAnEmailAddress;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let is_an_address = text.len() <= MOST_CHARACTERS
            && text.split_once('@').is_some_and(|(name, domain)| is_a_name(name) && is_a_domain(domain));
        if is_an_address {
            Ok(EmailAddress(text))
        } else {
            Err(NotAnEmailAddress)
        }
    }
}

impl From<EmailAddress> for String {
    fn from(address: EmailAddress) -> String {
        address.0
    }
}

fn is_a_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|character| character.is_ascii_alphanumeric() || MARKS_A_NAME_MAY_HOLD.contains(character))
}

fn is_a_domain(domain: &str) -> bool {
    domain.split('.').count() >= FEWEST_LABELS_OF_A_DOMAIN && domain.split('.').all(is_a_label)
}

fn is_a_label(label: &str) -> bool {
    (1..=MOST_CHARACTERS_OF_A_LABEL).contains(&label.len())
        && label.chars().all(|character| character.is_ascii_alphanumeric() || character == '-')
        && !label.starts_with('-')
        && !label.ends_with('-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_read(text: &str) -> bool {
        EmailAddress::try_from(text.to_string()).is_ok()
    }

    #[test]
    fn a_name_an_at_sign_and_a_domain_with_a_dot_is_an_address_kept_as_written() {
        let address = EmailAddress::try_from("Dana.Okafor@northwind.example".to_string()).unwrap();
        assert_eq!(address.as_str(), "Dana.Okafor@northwind.example");
        assert!(is_read("d@n.io"));
        assert!(is_read("o'brien+hiring@mail.north-wind.example"));
    }

    #[test]
    fn an_address_needs_one_at_sign_with_a_name_before_it() {
        assert!(!is_read(""));
        assert!(!is_read("northwind.example"));
        assert!(!is_read("@northwind.example"));
        assert!(!is_read("dana@okafor@northwind.example"));
    }

    #[test]
    fn a_name_holds_letters_digits_and_the_marks_a_browser_accepts_and_nothing_else() {
        assert!(!is_read("dana okafor@northwind.example"));
        assert!(!is_read("dana,ola@northwind.example"));
        assert!(!is_read("<dana>@northwind.example"));
        assert!(!is_read("dána@northwind.example"));
        assert!(!is_read("dana\n@northwind.example"));
    }

    #[test]
    fn a_domain_needs_a_dot_and_labels_of_letters_digits_and_inner_hyphens() {
        assert!(!is_read("dana@localhost"));
        assert!(!is_read("dana@northwind."));
        assert!(!is_read("dana@.example"));
        assert!(!is_read("dana@north..example"));
        assert!(!is_read("dana@-northwind.example"));
        assert!(!is_read("dana@northwind-.example"));
        assert!(!is_read("dana@north_wind.example"));
        assert!(!is_read("dana@northwind.example?subject=x"));
        assert!(is_read(&format!("dana@{}.example", "n".repeat(63))));
        assert!(!is_read(&format!("dana@{}.example", "n".repeat(64))));
    }

    #[test]
    fn an_address_may_be_254_characters_and_not_one_more() {
        let domain = format!("{0}.{0}.{0}.example", "n".repeat(60));
        let longest = format!("{}@{domain}", "d".repeat(254 - 1 - domain.len()));
        assert_eq!(longest.len(), 254);
        assert!(is_read(&longest));
        assert!(!is_read(&format!("d{longest}")));
    }

    #[test]
    fn an_address_is_read_and_written_as_a_json_string() {
        let read: EmailAddress = serde_json::from_str("\"dana@northwind.example\"").unwrap();
        assert_eq!(serde_json::to_string(&read).unwrap(), "\"dana@northwind.example\"");
        let refusal = serde_json::from_str::<EmailAddress>("\"dana\"").unwrap_err();
        assert!(refusal.to_string().contains("an email address is a name"), "{refusal}");
    }
}
