// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;

use sapiens_domain::Signature;
use windows::core::{HRESULT, PCWSTR};
use windows::Win32::Foundation::{CERT_E_UNTRUSTEDROOT, HWND, TRUST_E_NOSIGNATURE};
use windows::Win32::Security::WinTrust::{
    WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
    WTD_UI_NONE,
};

use super::text::wide;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SignatureInTheFile {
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

pub(super) fn in_the_file(path: &str) -> SignatureInTheFile {
    let path = wide(path);
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        ..Default::default()
    };
    let mut question = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &raw mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..Default::default()
    };
    let answer = ask_windows(&mut question);
    question.dwStateAction = WTD_STATEACTION_CLOSE;
    let _ = ask_windows(&mut question);
    if answer.is_ok() {
        SignatureInTheFile::OfATrustedDeveloper
    } else if answer == TRUST_E_NOSIGNATURE {
        SignatureInTheFile::Missing
    } else if answer == CERT_E_UNTRUSTEDROOT {
        SignatureInTheFile::OfNobodyWindowsTrusts
    } else {
        SignatureInTheFile::NotTold
    }
}

fn ask_windows(question: &mut WINTRUST_DATA) -> HRESULT {
    let mut what_is_asked = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: the question, and the file record and path it points to, are borrowed from `in_the_file` and live
    // until the call returns; each record states its own size.
    let answer = unsafe {
        WinVerifyTrust(HWND::default(), &raw mut what_is_asked, std::ptr::from_mut(question).cast::<c_void>())
    };
    HRESULT(answer)
}
