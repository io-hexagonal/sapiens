// SPDX-License-Identifier: AGPL-3.0-only
mod invitation_link;
mod json;
mod raw;

pub mod documents {
    pub use crate::invitation_link::{invitation_from_link, LinkRefusal, LinkRefusalReason};
    pub use crate::json::session_report_document;
}

pub mod c_interface {
    pub use crate::json::{
        begin_json, conclude_json, invitation_from_link_json, learn_json, not_covered_by_the_machine_json,
        observe_json, report_writer_json,
    };
    pub use crate::raw::{
        begin_raw, conclude_raw, free_session_raw, free_string_raw, into_raw, invitation_from_link_raw, learn_raw,
        not_covered_by_the_machine_raw, observe_raw, report_writer_raw, restart_rules_raw, SessionHandle,
    };
}
