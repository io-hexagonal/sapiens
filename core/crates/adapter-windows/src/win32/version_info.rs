// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};

use super::text::{text_up_to_its_end, wide};

const LANGUAGES_THE_FILE_IS_WRITTEN_IN: &str = "\\VarFileInfo\\Translation";
const UNITS_IN_ONE_LANGUAGE_AND_ITS_CODE_PAGE: usize = 2;

pub(super) fn description_in_the_file(path: &str) -> Option<String> {
    let path = wide(path);
    let information = version_information_in_the_file(&path)?;
    let languages = value_named(&information, LANGUAGES_THE_FILE_IS_WRITTEN_IN)?;
    let [language, code_page] = *languages.get(..UNITS_IN_ONE_LANGUAGE_AND_ITS_CODE_PAGE)? else { return None };
    let description =
        value_named(&information, &format!("\\StringFileInfo\\{language:04x}{code_page:04x}\\FileDescription"))?;
    Some(text_up_to_its_end(description)).filter(|description| !description.trim().is_empty())
}

fn version_information_in_the_file(path_ending_in_zero: &[u16]) -> Option<Vec<u8>> {
    let path = PCWSTR(path_ending_in_zero.as_ptr());
    // SAFETY: `wide` ended the path in a zero, and it lives until the call returns.
    let size = unsafe { GetFileVersionInfoSizeW(path, None) };
    if size == 0 {
        return None;
    }
    let mut information = vec![0u8; size as usize];
    // SAFETY: the call is given the size of the bytes it writes to, and writes no further.
    unsafe { GetFileVersionInfoW(path, None, size, information.as_mut_ptr().cast::<c_void>()) }.ok()?;
    Some(information)
}

fn value_named<'a>(information: &'a [u8], name: &str) -> Option<&'a [u16]> {
    let name = wide(name);
    let mut value: *mut c_void = std::ptr::null_mut();
    let mut units_or_bytes = 0u32;
    // SAFETY: the information is what `version_information_in_the_file` read whole, the name ends in a zero, and
    // both answers are written to values that live until the call returns.
    let was_found = unsafe {
        VerQueryValueW(
            information.as_ptr().cast::<c_void>(),
            PCWSTR(name.as_ptr()),
            &raw mut value,
            &raw mut units_or_bytes,
        )
    }
    .as_bool();
    if !was_found || value.is_null() || units_or_bytes == 0 {
        return None;
    }
    let start = value as usize;
    let first = information.as_ptr() as usize;
    let end_of_the_information = first + information.len();
    let units_that_fit = end_of_the_information.checked_sub(start)? / size_of::<u16>();
    let is_inside = start >= first && start.is_multiple_of(align_of::<u16>());
    let units = (units_or_bytes as usize).min(units_that_fit);
    // SAFETY: the value starts inside the information and is aligned, as `is_inside` says, and `units` end before
    // the information does; the slice borrows the information, so it does not outlive it.
    is_inside.then(|| unsafe { std::slice::from_raw_parts(value.cast::<u16>(), units) })
}
