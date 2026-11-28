// SPDX-License-Identifier: AGPL-3.0-only
// The evidence rules, for hosts that are not written in Rust.
//
// A session is created once, fed one request per second, and freed at the end. Requests and
// replies are UTF-8 JSON; the field names are documented in core/crates/sapiens-ffi/src/lib.rs
// and the types in core/crates/sapiens-domain. Use one session from one thread at a time.
//
// Every reply is a string owned by the caller: release it with sapiens_string_free.
#ifndef SAPIENS_CORE_H
#define SAPIENS_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct sapiens_session sapiens_session;

// Starts a session. Release it with sapiens_session_free.
sapiens_session *sapiens_session_new(void);

// Releases a session. NULL is ignored.
void sapiens_session_free(sapiens_session *session);

// Forgets the session's history: call when tracking starts again.
void sapiens_session_reset(sapiens_session *session);

// One second of observations in, the verdicts out. `request` is `length` bytes of JSON and need not end in NUL.
char *sapiens_session_observe(sapiens_session *session, const uint8_t *request, size_t length);

// Where apps come from in, the verdicts out again. Time does not move.
char *sapiens_session_learn(sapiens_session *session, const uint8_t *request, size_t length);

char *sapiens_session_begin(sapiens_session *session, const uint8_t *request, size_t length);

char *sapiens_session_conclude(sapiens_session *session, const uint8_t *request, size_t length);

char *sapiens_invitation_from_link(const uint8_t *request, size_t length);

// Releases a reply. NULL is ignored.
void sapiens_string_free(char *string);

// The version of the rules. A static string: do not free it.
const char *sapiens_core_version(void);

#ifdef __cplusplus
}
#endif

#endif
