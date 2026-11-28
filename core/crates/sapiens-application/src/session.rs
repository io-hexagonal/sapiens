// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, EvidenceJudge, Provenance, Report, SecondSnapshot, SessionClosing, SessionContext, SessionOpening,
    SessionReport,
};
use sapiens_ports::driving::EvidenceSession;

/// The evidence rules behind the driving port. Results are kept in memory only.
#[derive(Debug, Default)]
pub struct JudgeSession {
    judge: EvidenceJudge,
}

impl JudgeSession {
    pub fn new() -> Self {
        Self::default()
    }
}

impl EvidenceSession for JudgeSession {
    fn reset(&mut self) {
        self.judge.reset();
    }

    fn begin(&mut self, opening: SessionOpening) {
        self.judge.begin(opening);
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, context: &SessionContext) -> Report {
        self.judge.observe(snapshot, context)
    }

    fn learn(&mut self, origins: Vec<(String, Provenance)>) -> Report {
        self.judge.learn(origins)
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        self.judge.conclude(closing)
    }
}
