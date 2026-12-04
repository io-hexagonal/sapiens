// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::Signature;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(any(windows, test)),
    expect(dead_code, reason = "only the reading of Windows finds a signature, and other systems read nothing")
)]
pub(crate) enum SignatureInTheFile {
    OfATrustedDeveloper,
    OfNobodyWindowsTrusts,
    Missing,
    NotTold,
}

impl SignatureInTheFile {
    pub fn as_the_rules_name_it(self, may_be_signed_outside_its_own_file: bool) -> Signature {
        match self {
            SignatureInTheFile::OfATrustedDeveloper => Signature::Developer,
            SignatureInTheFile::OfNobodyWindowsTrusts => Signature::SelfSigned,
            SignatureInTheFile::Missing if may_be_signed_outside_its_own_file => Signature::Unknown,
            SignatureInTheFile::Missing => Signature::Unsigned,
            SignatureInTheFile::NotTold => Signature::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signature_windows_trusts_is_a_developers_wherever_the_program_is() {
        assert_eq!(SignatureInTheFile::OfATrustedDeveloper.as_the_rules_name_it(false), Signature::Developer);
        assert_eq!(SignatureInTheFile::OfATrustedDeveloper.as_the_rules_name_it(true), Signature::Developer);
    }

    #[test]
    fn a_signature_nobody_windows_trusts_made_is_self_signed() {
        assert_eq!(SignatureInTheFile::OfNobodyWindowsTrusts.as_the_rules_name_it(false), Signature::SelfSigned);
        assert_eq!(SignatureInTheFile::OfNobodyWindowsTrusts.as_the_rules_name_it(true), Signature::SelfSigned);
    }

    #[test]
    fn a_file_with_no_signature_is_unsigned_only_where_the_signature_has_to_be_in_the_file() {
        assert_eq!(SignatureInTheFile::Missing.as_the_rules_name_it(false), Signature::Unsigned);
        assert_eq!(
            SignatureInTheFile::Missing.as_the_rules_name_it(true),
            Signature::Unknown,
            "a program of Windows or from the Store is signed outside its file"
        );
    }

    #[test]
    fn a_signature_windows_did_not_tell_of_is_not_known() {
        assert_eq!(SignatureInTheFile::NotTold.as_the_rules_name_it(false), Signature::Unknown);
        assert_eq!(SignatureInTheFile::NotTold.as_the_rules_name_it(true), Signature::Unknown);
    }
}
