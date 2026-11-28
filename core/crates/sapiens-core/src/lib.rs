// SPDX-License-Identifier: AGPL-3.0-only

//! Composition root: the library a host links. It decides which session a host gets (the
//! evidence rules) and exports the C functions declared in `include/sapiens_core.h`.
//!
//! Every function here only wires two crates together; the behaviour is in `sapiens-ffi`
//! (the JSON and pointer handling) and `sapiens-application` (the session).

use std::ffi::c_char;

use sapiens_application::JudgeSession;
use sapiens_ffi::SessionHandle;

/// Starts a session. Release it with [`sapiens_session_free`].
#[no_mangle]
pub extern "C" fn sapiens_session_new() -> *mut SessionHandle {
    sapiens_ffi::into_raw(Box::new(JudgeSession::new()))
}

/// Releases a session. A null pointer is ignored.
///
/// # Safety
/// `session` must be null or a pointer from [`sapiens_session_new`] that has not been freed.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_free(session: *mut SessionHandle) {
    // SAFETY: forwarded from the caller.
    unsafe { sapiens_ffi::free_session(session) }
}

/// Forgets the session's history: call when tracking starts again.
///
/// # Safety
/// `session` must be null or a live pointer from [`sapiens_session_new`], used from one thread at a time.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_reset(session: *mut SessionHandle) {
    // SAFETY: forwarded from the caller.
    unsafe { sapiens_ffi::reset_raw(session) }
}

/// One second of observations in (`{"snapshot": ..., "context": ...}`), the verdicts out
/// (`{"report": ...}` or `{"error": ...}`). Release the reply with [`sapiens_string_free`].
///
/// # Safety
/// `session` as for [`sapiens_session_reset`]; `request` must be null or point to `length` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_observe(
    session: *mut SessionHandle,
    request: *const u8,
    length: usize,
) -> *mut c_char {
    // SAFETY: forwarded from the caller.
    unsafe { sapiens_ffi::observe_raw(session, request, length) }
}

/// Where apps come from in (`{"origins": {...}}`), the verdicts out again. Time does not move.
///
/// # Safety
/// As for [`sapiens_session_observe`].
#[no_mangle]
pub unsafe extern "C" fn sapiens_session_learn(
    session: *mut SessionHandle,
    request: *const u8,
    length: usize,
) -> *mut c_char {
    // SAFETY: forwarded from the caller.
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

/// Releases a reply. A null pointer is ignored.
///
/// # Safety
/// `string` must be null or a reply from this library that has not been freed.
#[no_mangle]
pub unsafe extern "C" fn sapiens_string_free(string: *mut c_char) {
    // SAFETY: forwarded from the caller.
    unsafe { sapiens_ffi::free_string(string) }
}

/// The version of the rules, as a static string the host must not free.
#[no_mangle]
pub extern "C" fn sapiens_core_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
