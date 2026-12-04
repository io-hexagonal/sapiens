// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::{c_char, CStr};

use sapiens_ffi::c_interface::free_string_raw;

pub fn value(json: &str) -> serde_json::Value {
    serde_json::from_str(json).expect("the text is JSON")
}

pub fn reply_read_then_freed(pointer: *mut c_char) -> serde_json::Value {
    assert!(!pointer.is_null(), "a reply is always returned");
    let text = unsafe { CStr::from_ptr(pointer) }.to_str().unwrap().to_owned();
    unsafe { free_string_raw(pointer) };
    value(&text)
}
