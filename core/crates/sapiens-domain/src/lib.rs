// SPDX-License-Identifier: AGPL-3.0-only

//! The evidence rules. Nothing in this crate reads from the machine: a host describes one
//! second of what it saw in a [`SecondSnapshot`], and the [`EvidenceJudge`] answers with a
//! verdict per app. The types carry `serde` derives so that any host can pass them as JSON.

pub mod base64url;
mod blind_spot;
mod conclude_refusal;
mod evidence;
mod evidence_line;
mod focus_stretch;
mod format_version;
mod invitation;
pub mod invitation_link;
mod judge;
mod observation_level;
mod policy;
mod required_nullable;
mod session_closing;
mod session_evidence;
mod session_opening;
mod session_report;
mod signatures;
mod snapshot;
mod utc_timestamp;

pub use blind_spot::BlindSpot;
pub use conclude_refusal::ConcludeRefusal;
pub use evidence::{
    AiFinding, AppEvidence, Assessment, EvidenceLeaf, Level, Provenance, Report, Signature, TotalSeconds,
};
pub use evidence_line::EvidenceLine;
pub use focus_stretch::{FocusStretch, StretchWithoutLength};
pub use format_version::{FormatVersion, UnknownVersion};
pub use invitation::{InvalidInvitation, Invitation, InvitationFields};
pub use judge::EvidenceJudge;
pub use observation_level::ObservationLevel;
pub use policy::Policy;
pub use session_closing::{EndedBy, SessionClosing};
pub use session_evidence::{AppOverTheSession, OriginsWanted, SessionEvidence};
pub use session_opening::{InvitationMissing, SessionOpening};
pub use session_report::{AppReport, SessionFinding, SessionReport, SessionSummary, UsageSeconds};
pub use snapshot::{ConnectionBurst, InputCounts, SecondSnapshot, SessionContext, WindowFact};
pub use utc_timestamp::{NotAUtcTimestamp, UtcTimestamp};
