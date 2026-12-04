// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};

use sapiens_ports::driving::EvidenceSession;

use crate::json::{
    begin_json, conclude_json, error_json, error_json_until_the_rules_restart, invitation_from_link_json, learn_json,
    not_covered_by_the_machine_json, observe_json, report_writer_json,
};

const REPLY_WHEN_A_REPLY_CONTAINS_A_NUL_BYTE: &CStr = c"{\"error\":\"the reply contained a NUL byte\"}";

#[expect(missing_debug_implementations, reason = "the session is a trait object, which is not asked to be printable")]
pub struct SessionHandle {
    session: Box<dyn EvidenceSession>,
    has_panicked_since_its_rules_were_restarted: bool,
}

pub fn into_raw(session: Box<dyn EvidenceSession>) -> *mut SessionHandle {
    Box::into_raw(Box::new(SessionHandle { session, has_panicked_since_its_rules_were_restarted: false }))
}

/// # Safety
/// `handle` must be null or an unfreed pointer from [`into_raw`] that no other call is using.
pub unsafe fn free_session_raw(handle: *mut SessionHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// # Safety
/// `string` must be null or an unfreed reply from this library.
pub unsafe fn free_string_raw(string: *mut c_char) {
    if !string.is_null() {
        drop(unsafe { CString::from_raw(string) });
    }
}

/// # Safety
/// `handle` must be null or a live pointer from [`into_raw`] used by no other call.
pub unsafe fn restart_rules_raw(handle: *mut SessionHandle) {
    let Some(handle) = (unsafe { handle.as_mut() }) else { return };
    let outcome = catch_unwind(AssertUnwindSafe(|| handle.session.restart_rules()));
    handle.has_panicked_since_its_rules_were_restarted = outcome.is_err();
}

/// # Safety
/// `handle` must be null or a live pointer from [`into_raw`] used by no other call, and `request` must be null or
/// point to `request_byte_count` readable bytes.
pub unsafe fn observe_raw(
    handle: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { call(handle, request_utf8_json, request_byte_count, observe_json) }
}

/// # Safety
/// As for [`observe_raw`].
pub unsafe fn learn_raw(
    handle: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { call(handle, request_utf8_json, request_byte_count, learn_json) }
}

/// # Safety
/// As for [`observe_raw`].
pub unsafe fn begin_raw(
    handle: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { call(handle, request_utf8_json, request_byte_count, begin_json) }
}

/// # Safety
/// As for [`observe_raw`].
pub unsafe fn conclude_raw(
    handle: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> *mut c_char {
    unsafe { call(handle, request_utf8_json, request_byte_count, conclude_json) }
}

/// # Safety
/// `request` must be null or point to `request_byte_count` readable bytes.
pub unsafe fn invitation_from_link_raw(request_utf8_json: *const u8, request_byte_count: usize) -> *mut c_char {
    unsafe {
        call_without_a_session(
            request_utf8_json,
            request_byte_count,
            invitation_from_link_json,
            "the invitation link could not be read",
        )
    }
}

/// # Safety
/// As for [`invitation_from_link_raw`].
pub unsafe fn not_covered_by_the_machine_raw(request_utf8_json: *const u8, request_byte_count: usize) -> *mut c_char {
    unsafe {
        call_without_a_session(
            request_utf8_json,
            request_byte_count,
            not_covered_by_the_machine_json,
            "the machine could not be read",
        )
    }
}

/// # Safety
/// As for [`invitation_from_link_raw`].
pub unsafe fn report_writer_raw(request_utf8_json: *const u8, request_byte_count: usize) -> *mut c_char {
    unsafe {
        call_without_a_session(
            request_utf8_json,
            request_byte_count,
            report_writer_json,
            "the report writer could not be checked",
        )
    }
}

unsafe fn call_without_a_session(
    request_utf8_json: *const u8,
    request_byte_count: usize,
    action: fn(&str) -> String,
    reply_when_the_action_fails: &str,
) -> *mut c_char {
    let reply = match unsafe { text_of(request_utf8_json, request_byte_count) } {
        Err(refusal) => error_json(refusal),
        Ok(text) => catch_unwind(|| action(text)).unwrap_or_else(|_| error_json(reply_when_the_action_fails)),
    };
    into_c_string(reply)
}

unsafe fn call(
    handle: *mut SessionHandle,
    request_utf8_json: *const u8,
    request_byte_count: usize,
    action: fn(&mut dyn EvidenceSession, &str) -> String,
) -> *mut c_char {
    let reply = match unsafe { handle.as_mut() } {
        None => error_json("the session pointer is null"),
        Some(handle) if handle.has_panicked_since_its_rules_were_restarted => {
            error_json_until_the_rules_restart("an earlier call failed: restart its rules before using it again")
        }
        Some(handle) => match unsafe { text_of(request_utf8_json, request_byte_count) } {
            Err(refusal) => error_json(refusal),
            Ok(text) => {
                let outcome = catch_unwind(AssertUnwindSafe(|| action(handle.session.as_mut(), text)));
                outcome.unwrap_or_else(|_| {
                    handle.has_panicked_since_its_rules_were_restarted = true;
                    error_json_until_the_rules_restart(
                        "the rules failed on this request: restart its rules before using it again",
                    )
                })
            }
        },
    };
    into_c_string(reply)
}

unsafe fn text_of<'request>(
    request_utf8_json: *const u8,
    request_byte_count: usize,
) -> Result<&'request str, &'static str> {
    if request_utf8_json.is_null() {
        return Err("the request pointer is null");
    }
    let bytes = unsafe { std::slice::from_raw_parts(request_utf8_json, request_byte_count) };
    std::str::from_utf8(bytes).map_err(|_| "the request is not UTF-8")
}

fn into_c_string(text: String) -> *mut c_char {
    CString::new(text).unwrap_or_else(|_| REPLY_WHEN_A_REPLY_CONTAINS_A_NUL_BYTE.to_owned()).into_raw()
}
