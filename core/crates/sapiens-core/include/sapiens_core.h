// SPDX-License-Identifier: AGPL-3.0-only
#ifndef SAPIENS_CORE_H
#define SAPIENS_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct sapiens_session sapiens_session;

sapiens_session *sapiens_session_new(void);

void sapiens_session_free(sapiens_session *session_or_null);

void sapiens_session_restart_rules(sapiens_session *session_or_null);

char *sapiens_session_observe(sapiens_session *session, const uint8_t *request_utf8_json, size_t request_byte_count);

char *sapiens_session_learn(sapiens_session *session, const uint8_t *request_utf8_json, size_t request_byte_count);

char *sapiens_session_begin(sapiens_session *session, const uint8_t *request_utf8_json, size_t request_byte_count);

char *sapiens_session_conclude(sapiens_session *session, const uint8_t *request_utf8_json, size_t request_byte_count);

char *sapiens_invitation_from_link(const uint8_t *request_utf8_json, size_t request_byte_count);

char *sapiens_not_covered_by_the_machine(const uint8_t *request_utf8_json, size_t request_byte_count);
char *sapiens_report_writer(const uint8_t *request_utf8_json, size_t request_byte_count);

void sapiens_string_free(char *reply_or_null);

const char *sapiens_core_version(void);

#ifdef __cplusplus
}
#endif

#endif
