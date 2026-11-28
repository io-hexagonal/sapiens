// SPDX-License-Identifier: AGPL-3.0-only

//! What a host may ask of the evidence rules.

use sapiens_domain::{
    ConcludeRefusal, Provenance, Report, SecondSnapshot, SessionClosing, SessionContext, SessionOpening, SessionReport,
};

/// One session of judging: from the moment tracking starts until it stops.
pub trait EvidenceSession {
    /// Forgets everything. Call when a new session begins.
    fn reset(&mut self);

    fn begin(&mut self, opening: SessionOpening);

    /// Takes in one second of observations and returns the verdict for every app.
    ///
    /// When the report lists apps under `wants_origin`, every AI verdict is being withheld
    /// until [`learn`](Self::learn) says where those apps come from. One call to `learn`
    /// that answers for every listed app settles it.
    fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report;

    /// Records where apps come from and returns the verdicts again. Time does not move.
    fn learn(&mut self, origins: Vec<(String, Provenance)>) -> Report;

    /// # Errors
    /// Refuses when no session was begun, and while the origin of an app that bears on a finding is wanted.
    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal>;
}
