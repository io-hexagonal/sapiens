// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_char;

use sapiens_application::JudgeSession;
use sapiens_ffi::SessionHandle;

#[no_mangle]
pub extern "C" fn sapiens_session_new() -> *mut SessionHandle {
    sapiens_ffi::into_raw(Box::new(JudgeSession::new()))
}

/// # Safety
/// `session` must be null or an unfreed pointer from [`sapiens_session_new`] that no other call is using.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_free(session: *mut SessionHandle) {
    unsafe { sapiens_ffi::free_session(session) }
}

/// # Safety
/// `session` must be null or a live pointer from [`sapiens_session_new`] used by no other call.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_reset(session: *mut SessionHandle) {
    unsafe { sapiens_ffi::reset_raw(session) }
}

/// # Safety
/// `session` must be null or a live pointer from [`sapiens_session_new`] used by no other call.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_restart_rules(session: *mut SessionHandle) {
    unsafe { sapiens_ffi::restart_rules_raw(session) }
}

/// # Safety
/// `session` must be null or a live pointer from [`sapiens_session_new`] used by no other call, and `request` must
/// be null or point to `length` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_observe(
    session: *mut SessionHandle,
    request: *const u8,
    length: usize,
) -> *mut c_char {
    unsafe { sapiens_ffi::observe_raw(session, request, length) }
}

/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_learn(
    session: *mut SessionHandle,
    request: *const u8,
    length: usize,
) -> *mut c_char {
    unsafe { sapiens_ffi::learn_raw(session, request, length) }
}

/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_begin(
    session: *mut SessionHandle,
    request: *const u8,
    length: usize,
) -> *mut c_char {
    unsafe { sapiens_ffi::begin_raw(session, request, length) }
}

/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_conclude(
    session: *mut SessionHandle,
    request: *const u8,
    length: usize,
) -> *mut c_char {
    unsafe { sapiens_ffi::conclude_raw(session, request, length) }
}

/// # Safety
/// `request` must be null or point to `length` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn sapiens_invitation_from_link(request: *const u8, length: usize) -> *mut c_char {
    unsafe { sapiens_ffi::invitation_from_link_raw(request, length) }
}

/// # Safety
/// As for [`sapiens_invitation_from_link`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_not_covered_by_the_machine(request: *const u8, length: usize) -> *mut c_char {
    unsafe { sapiens_ffi::not_covered_by_the_machine_raw(request, length) }
}

/// # Safety
/// `string` must be null or an unfreed reply from this library.
#[no_mangle]
pub unsafe extern "C" fn sapiens_string_free(string: *mut c_char) {
    unsafe { sapiens_ffi::free_string(string) }
}

#[no_mangle]
pub extern "C" fn sapiens_core_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
