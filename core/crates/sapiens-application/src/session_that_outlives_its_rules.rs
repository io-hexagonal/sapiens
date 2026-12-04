// SPDX-License-Identifier: AGPL-3.0-only
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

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

    fn restart_the_rules(&mut self) {
        let _ = catch_unwind(AssertUnwindSafe(|| self.session.restart_rules()));
    }

    fn once_more_on_restarted_rules<Answer>(
        &mut self,
        call: impl FnOnce(&mut dyn EvidenceSession) -> Answer,
    ) -> Answer {
        self.restart_the_rules();
        match catch_unwind(AssertUnwindSafe(|| call(self.session.as_mut()))) {
            Ok(answer) => answer,
            Err(failure) => {
                self.restart_the_rules();
                resume_unwind(failure)
            }
        }
    }
}

impl EvidenceSession for SessionThatOutlivesItsRules {
    fn begin(&mut self, opening: SessionOpening) {
        if catch_unwind(AssertUnwindSafe(|| self.session.begin(opening.clone()))).is_err() {
            self.once_more_on_restarted_rules(|session| session.begin(opening));
        }
    }

    fn restart_rules(&mut self) {
        self.restart_the_rules();
    }

    fn observe(&mut self, snapshot: &SecondSnapshot, environment: &Environment) -> EvidenceThisSecond {
        let outcome = catch_unwind(AssertUnwindSafe(|| self.session.observe(snapshot, environment)));
        outcome.unwrap_or_else(|_| self.once_more_on_restarted_rules(|session| session.learn(Vec::new())))
    }

    fn learn(&mut self, origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
        let outcome = catch_unwind(AssertUnwindSafe(|| self.session.learn(origins)));
        outcome.unwrap_or_else(|_| self.once_more_on_restarted_rules(|session| session.learn(Vec::new())))
    }

    fn conclude(&mut self, closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
        if let Ok(outcome) = catch_unwind(AssertUnwindSafe(|| self.session.conclude(closing.clone()))) {
            return outcome;
        }
        self.restart_the_rules();
        if let Ok(outcome) = catch_unwind(AssertUnwindSafe(|| self.session.conclude(closing))) {
            return outcome;
        }
        self.restart_the_rules();
        Err(ConcludeRefusal::RulesFailedAgain)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    struct RulesThatAlwaysFail {
        restarts: Rc<Cell<u32>>,
    }

    impl EvidenceSession for RulesThatAlwaysFail {
        fn begin(&mut self, _opening: SessionOpening) {
            panic!("told to fail");
        }

        fn restart_rules(&mut self) {
            self.restarts.set(self.restarts.get() + 1);
        }

        fn observe(&mut self, _snapshot: &SecondSnapshot, _environment: &Environment) -> EvidenceThisSecond {
            panic!("told to fail");
        }

        fn learn(&mut self, _origins: Vec<(String, Origin)>) -> EvidenceThisSecond {
            panic!("told to fail");
        }

        fn conclude(&mut self, _closing: SessionClosing) -> Result<SessionReport, ConcludeRefusal> {
            panic!("told to fail");
        }
    }

    fn session_whose_rules_always_fail() -> (SessionThatOutlivesItsRules, Rc<Cell<u32>>) {
        let restarts = Rc::new(Cell::new(0));
        (
            SessionThatOutlivesItsRules::around(Box::new(RulesThatAlwaysFail { restarts: Rc::clone(&restarts) })),
            restarts,
        )
    }

    fn closing() -> SessionClosing {
        serde_json::from_value(serde_json::json!({
            "endedAt": "2026-12-04T10:45:00Z", "endedBy": "candidate", "writtenBy": {"version": "0.1", "build": "1"}
        }))
        .unwrap()
    }

    #[test]
    fn a_conclusion_that_fails_twice_is_refused_after_the_rules_are_restarted_and_nothing_unwinds() {
        let (mut session, restarts) = session_whose_rules_always_fail();
        assert_eq!(session.conclude(closing()), Err(ConcludeRefusal::RulesFailedAgain));
        assert_eq!(restarts.get(), 2, "once before the second try, once after it");
    }

    #[test]
    fn every_other_call_that_fails_twice_is_passed_on_with_the_rules_restarted_after_each_try() {
        let opening: SessionOpening = serde_json::from_value(serde_json::json!({
            "invitation": null, "startedAt": "2026-12-04T10:00:00Z", "isRehearsal": true
        }))
        .unwrap();
        let snapshot: SecondSnapshot = serde_json::from_value(serde_json::json!({"isNetworkVisible": true})).unwrap();
        let environment: Environment = serde_json::from_value(serde_json::json!({
            "canReadKeyboardFocus": true, "canCountInput": true, "canReadWhetherWindowsHideFromCapture": true,
            "canReadSoundInputs": true, "canReadCameras": true, "displayCount": 1, "isMirrored": false,
            "isVirtualMachine": false
        }))
        .unwrap();
        let calls: [&dyn Fn(&mut SessionThatOutlivesItsRules); 3] = [
            &|session| session.begin(opening.clone()),
            &|session| drop(session.observe(&snapshot, &environment)),
            &|session| drop(session.learn(Vec::new())),
        ];
        for call in calls {
            let (mut session, restarts) = session_whose_rules_always_fail();
            assert!(catch_unwind(AssertUnwindSafe(|| call(&mut session))).is_err());
            assert_eq!(restarts.get(), 2);
        }
    }
}
