// SPDX-License-Identifier: AGPL-3.0-only
use std::panic::{catch_unwind, AssertUnwindSafe};

use sapiens_domain::{
    ConcludeRefusal, Environment, EvidenceThisSecond, Origin, SecondSnapshot, SessionClosing, SessionOpening,
    SessionReport,
};
use sapiens_ports::driving::EvidenceSession;

use crate::session::JudgeSession;

pub fn session_for_a_host() -> Box<dyn EvidenceSession> {
    Box::new(SessionThatOutlivesItsRules::around(Box::new(JudgeSession::new())))
}

pub(crate) struct SessionThatOutlivesItsRules {
    session: Box<dyn EvidenceSession>,
}

impl SessionThatOutlivesItsRules {
    pub(crate) fn around(session: Box<dyn EvidenceSession>) -> Self {
        SessionThatOutlivesItsRules { session }
    }

    fn evidence_after_restarting_the_rules(&mut self) -> EvidenceThisSecond {
        self.session.restart_rules();
        self.session.learn(Vec::new())
    }
}

impl EvidenceSession for SessionThatOutlivesItsRules {
    fn begin(&mut self, opening: SessionOpening) {
        self.session.begin(opening);
    }

    fn restart_rules(&mut self) {
        self.session.restart_rules();
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        let outcome = catch_unwind(AssertUnwindSafe(|| self.session.observe(snapshot, environment)));
        outcome.unwrap_or_else(|_| self.evidence_after_restarting_the_rules())
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        let outcome = catch_unwind(AssertUnwindSafe(|| self.session.learn(origins)));
        outcome.unwrap_or_else(|_| self.evidence_after_restarting_the_rules())
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        let outcome = catch_unwind(AssertUnwindSafe(|| self.session.conclude(closing.clone())));
        outcome.unwrap_or_else(|_| {
            self.session.restart_rules();
            self.session.conclude(closing)
        })
    }
}
