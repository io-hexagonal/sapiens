// SPDX-License-Identifier: AGPL-3.0-only

//! The C-shaped half: pointers in, pointers out. The exported symbols themselves are declared
//! in the composition root (`sapiens-core`), which decides which session to hand out.

use std::ffi::{c_char, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};

use sapiens_ports::driving::EvidenceSession;

use crate::json::{begin_json, conclude_json, error_json, invitation_from_link_json, learn_json, observe_json};

/// A session owned by the host. Created by [`into_raw`], released by [`free_session`].
#[allow(missing_debug_implementations)] // Opaque to the host; there is nothing useful to print.
pub struct SessionHandle {
    session: Box<dyn EvidenceSession>,
    /// Set when a call panicked: the session's history can no longer be trusted.
    is_broken: bool,
}

/// Gives a session to the host. The host must pass the pointer to [`free_session`] exactly once.
pub fn into_raw(session: Box<dyn EvidenceSession>) -> *mut SessionHandle {
    Box::into_raw(Box::new(SessionHandle { session, is_broken: false }))
}

/// Releases a session. A null pointer is ignored.
///
/// # Safety
/// `handle` must be null or a pointer from [`into_raw`] that has not been freed, and no other
/// call may be using it.
pub unsafe fn free_session(handle: *mut SessionHandle) {
    if !handle.is_null() {
        // SAFETY: the caller promises this came from `into_raw` and is freed once.
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// Releases a string returned by this library. A null pointer is ignored.
///
/// # Safety
/// `string` must be null or a pointer returned by [`observe_raw`] or [`learn_raw`] that has
/// not been freed.
pub unsafe fn free_string(string: *mut c_char) {
    if !string.is_null() {
        // SAFETY: the caller promises this came from `CString::into_raw` in this library.
        drop(unsafe { CString::from_raw(string) });
    }
}

/// Forgets the session's history, and clears the broken state left by a failed call.
///
/// # Safety
/// `handle` must be null or a live pointer from [`into_raw`], used from one thread at a time.
pub unsafe fn reset_raw(handle: *mut SessionHandle) {
    // SAFETY: the caller promises the pointer is live and not shared.
    let Some(handle) = (unsafe { handle.as_mut() }) else { return };
    let outcome = catch_unwind(AssertUnwindSafe(|| handle.session.reset()));
    handle.is_broken = outcome.is_err();
}

/// One second of observations in, the verdicts out. Always returns a string to free with
/// [`free_string`]; on failure the string is `{"error": ...}`.
///
/// # Safety
/// `handle` must be null or a live pointer from [`into_raw`], used from one thread at a time.
/// `request` must be null or point to `length` readable bytes.
pub unsafe fn observe_raw(handle: *mut SessionHandle, request: *const u8, length: usize) -> *mut c_char {
    // SAFETY: forwarded from the caller.
    unsafe { call(handle, request, length, observe_json) }
}

/// Where apps come from in, the verdicts out again. Same rules as [`observe_raw`].
///
/// # Safety
/// As for [`observe_raw`].
pub unsafe fn learn_raw(handle: *mut SessionHandle, request: *const u8, length: usize) -> *mut c_char {
    // SAFETY: forwarded from the caller.
    unsafe { call(handle, request, length, learn_json) }
}

/// # Safety
/// As for [`observe_raw`].
pub unsafe fn begin_raw(handle: *mut SessionHandle, request: *const u8, length: usize) -> *mut c_char {
    unsafe { call(handle, request, length, begin_json) }
}

/// # Safety
/// As for [`observe_raw`].
pub unsafe fn conclude_raw(handle: *mut SessionHandle, request: *const u8, length: usize) -> *mut c_char {
    unsafe { call(handle, request, length, conclude_json) }
}

/// # Safety
/// `request` must be null or point to `length` readable bytes.
pub unsafe fn invitation_from_link_raw(request: *const u8, length: usize) -> *mut c_char {
    let reply = match unsafe { text_of(request, length) } {
        Err(refusal) => error_json(refusal),
        Ok(text) => catch_unwind(|| invitation_from_link_json(text))
            .unwrap_or_else(|_| error_json("the invitation link could not be read")),
    };
    into_c_string(reply)
}

unsafe fn call(
    handle: *mut SessionHandle,
    request: *const u8,
    length: usize,
    action: fn(&mut dyn EvidenceSession, &str) -> String,
) -> *mut c_char {
    let reply = match unsafe { handle.as_mut() } {
        None => error_json("the session pointer is null"),
        Some(handle) if handle.is_broken => {
            error_json("an earlier call failed: reset the session before using it again")
        }
        Some(handle) => match unsafe { text_of(request, length) } {
            Err(refusal) => error_json(refusal),
            Ok(text) => {
                let outcome = catch_unwind(AssertUnwindSafe(|| action(handle.session.as_mut(), text)));
                outcome.unwrap_or_else(|_| {
                    handle.is_broken = true;
                    error_json("the rules failed on this request: reset the session before using it again")
                })
            }
        },
    };
    into_c_string(reply)
}

unsafe fn text_of<'request>(request: *const u8, length: usize) -> Result<&'request str, &'static str> {
    if request.is_null() {
        return Err("the request pointer is null");
    }
    let bytes = unsafe { std::slice::from_raw_parts(request, length) };
    std::str::from_utf8(bytes).map_err(|_| "the request is not UTF-8")
}

fn into_c_string(text: String) -> *mut c_char {
    // JSON escapes control characters, so a NUL byte cannot appear; fall back to a fixed reply if it somehow does.
    CString::new(text).unwrap_or_else(|_| c"{\"error\":\"the reply contained a NUL byte\"}".to_owned()).into_raw()
}
