// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

mod base64;
pub mod base64url;
mod blind_spot;
mod camera_and_microphone;
mod conclude_refusal;
mod device_facts;
mod email_address;
mod evidence;
mod evidence_line;
mod field_of_a_later_version;
mod focus_stretch;
mod format_version;
mod icon;
mod invitation;
pub mod invitation_link;
mod judge;
mod listed;
mod logo;
mod observation_level;
mod origin;
mod policy;
mod report_key;
mod report_version;
mod report_writer;
mod required_nullable;
mod session_closing;
mod session_evidence;
mod session_opening;
mod session_report;
mod small_image;
mod snapshot;
mod utc_timestamp;
mod wording;

pub use blind_spot::BlindSpot;
pub use camera_and_microphone::{
    CameraAndMicrophone, CameraAndMicrophoneFinding, CameraAndMicrophoneLevel, DeviceLine, LinesOfAnApp,
    SoftwareDevices,
};
pub use conclude_refusal::ConcludeRefusal;
pub use device_facts::{Camera, DeclaredDeviceKind, DeviceProvider, SoundInput};
pub use email_address::{EmailAddress, NotAnEmailAddress};
pub use evidence::{AiFinding, AppEvidence, EvidenceThisSecond, FindingLevel, Surface, Usage, UsageSeconds};
pub use evidence_line::{EvidenceLine, InvalidEvidenceLine};
pub use focus_stretch::FocusStretch;
pub use format_version::{FormatVersion, UnknownVersion};
pub use icon::Icon;
pub use invitation::{InvalidInvitation, Invitation};
pub use judge::{not_covered_by_the_machine, EvidenceJudge};
pub use logo::Logo;
pub use observation_level::ObservationLevel;
pub use origin::{Origin, Signature};
pub use policy::Policy;
pub use report_key::{NotAReportKey, ReportKey};
pub use report_version::{ReportVersion, UnknownReportVersion};
pub use report_writer::{InvalidReportWriter, ReportWriter};
pub use required_nullable::required_nullable;
pub use session_closing::{EndedBy, SessionClosing};
pub use session_evidence::{AppOverTheSession, DevicesOverTheSession, OriginsWanted, SessionEvidence};
pub use session_opening::SessionOpening;
pub use session_report::{AppReport, InvalidSessionReport, SessionFinding, SessionReport, SessionSummary};
pub use small_image::{InvalidSmallImage, SmallImageProblem};
pub use snapshot::{ConnectionBurst, Environment, InputCounts, SecondSnapshot, WindowFact};
pub use utc_timestamp::{NotAUtcTimestamp, UtcTimestamp};
