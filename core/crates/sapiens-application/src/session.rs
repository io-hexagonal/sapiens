// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_domain::{
    ConcludeRefusal, Environment, EvidenceJudge, EvidenceThisSecond, Origin, SecondSnapshot, SessionClosing,
    SessionOpening, SessionReport,
};
use sapiens_ports::driving::EvidenceSession;

#[derive(Debug, Default)]
pub struct JudgeSession {
    opening: Option<SessionOpening>,
    judge: EvidenceJudge,
}

impl JudgeSession {
    pub fn new() -> Self {
        Self::default()
    }

    fn forget_the_session(&mut self) {
        *self = Self::default();
    }
}

impl EvidenceSession for JudgeSession {
    fn begin(&mut self, opening: SessionOpening) {
        self.forget_the_session();
        let judge = EvidenceJudge::at(opening.level());
        *self = JudgeSession { opening: Some(opening), judge };
    }

    fn restart_rules(&mut self) {
        self.judge = self.judge.restarted();
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        self.judge.observe(snapshot, environment)
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        self.judge.learn(origins)
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        let opening = self.opening.as_ref().ok_or(ConcludeRefusal::NotBegun)?;
        let report = SessionReport::of(opening, closing, self.judge.evidence_over_the_session()?);
        self.forget_the_session();
        Ok(report)
    }
}
