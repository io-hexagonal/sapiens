// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, Provenance, Report, SecondSnapshot, SessionClosing, SessionContext, SessionOpening, SessionReport,
};

pub trait EvidenceSession {
    fn reset(&mut self);

    fn begin(&mut self, opening: SessionOpening);

    fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report;

    fn learn(&mut self, origins: Vec<(String, Provenance)>) -> Report;

    /// # Errors
    /// Refuses when no session was begun, and while the origin of an app that bears on a finding is wanted.
    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal>;
}
