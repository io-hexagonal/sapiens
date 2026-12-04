// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_char;

use sapiens_application::session_for_a_host;
use sapiens_ffi::c_interface::{self, SessionHandle};

#[no_mangle]
pub extern "C" fn sapiens_session_new() -> *mut SessionHandle {
    c_interface::into_raw(session_for_a_host())
}

/// # Safety
/// `session` must be null or an unfreed pointer from [`sapiens_session_new`] that no other call is using.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_free(session: *mut SessionHandle) {
    unsafe { c_interface::free_session_raw(session) }
}

/// # Safety
/// `session` must be null or a live pointer from [`sapiens_session_new`] used by no other call.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_restart_rules(session: *mut SessionHandle) {
    unsafe { c_interface::restart_rules_raw(session) }
}

/// # Safety
/// `session` must be null or a live pointer from [`sapiens_session_new`] used by no other call, and `request_utf8_json`
/// must be null or point to `request_byte_count` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_observe(
    session: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { c_interface::observe_raw(session, request_utf8_json, request_byte_count) }
}

/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_learn(
    session: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { c_interface::learn_raw(session, request_utf8_json, request_byte_count) }
}

/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_begin(
    session: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { c_interface::begin_raw(session, request_utf8_json, request_byte_count) }
}

/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_conclude(
    session: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { c_interface::conclude_raw(session, request_utf8_json, request_byte_count) }
}

/// # Safety
/// `request_utf8_json` must be null or point to `request_byte_count` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn sapiens_invitation_from_link(
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { c_interface::invitation_from_link_raw(request_utf8_json, request_byte_count) }
}

/// # Safety
/// As for [`sapiens_invitation_from_link`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_not_covered_by_the_machine(
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { c_interface::not_covered_by_the_machine_raw(request_utf8_json, request_byte_count) }
}

/// # Safety
/// As for [`sapiens_invitation_from_link`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_report_writer(request_utf8_json: *const u8, request_byte_count: usize) -> *mut c_char {
    unsafe { c_interface::report_writer_raw(request_utf8_json, request_byte_count) }
}

/// # Safety
/// `string` must be null or an unfreed reply from this library.
#[no_mangle]
pub unsafe extern "C" fn sapiens_string_free(string: *mut c_char) {
    unsafe { c_interface::free_string_raw(string) }
}

#[no_mangle]
pub extern "C" fn sapiens_core_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
