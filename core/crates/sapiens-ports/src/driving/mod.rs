// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, Environment, EvidenceThisSecond, Origin, SecondSnapshot, SessionClosing, SessionOpening,
    SessionReport,
};

pub trait EvidenceSession {
    fn reset(&mut self);

    fn begin(&mut self, opening: SessionOpening);

    fn restart_rules(&mut self);

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond;

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond;

    /// # Errors
    /// Refuses when no session was begun, and while the origin of an app that bears on a finding is wanted.
    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal>;
}
