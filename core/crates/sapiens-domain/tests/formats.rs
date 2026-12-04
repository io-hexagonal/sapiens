// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
use sapiens_domain::{Invitation, SessionReport};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

const INVITATION_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/invitation.json");
const INVITATION_CASES: &str = include_str!("../../../fixtures/formats/invitation-cases.json");
const REPORT_AS_SPECIFIED: &str = include_str!("../../../fixtures/formats/report.json");
const REPORT_CASES: &str = include_str!("../../../fixtures/formats/report-cases.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ChangedDocument {
    case: String,
    #[serde(default)]
    set: serde_json::Map<String, Value>,
    #[serde(default)]
    remove: Vec<String>,
    link: Option<String>,
    is_accepted: bool,
    refusal: Option<String>,
}

impl ChangedDocument {
    fn applied_to(&self, as_specified: &str) -> Value {
        let mut document: Value = serde_json::from_str(as_specified).unwrap();
        for (pointer, value) in &self.set {
            let (holder, field) = pointer.rsplit_once('/').unwrap();
            document.pointer_mut(holder).unwrap()[field] = value.clone();
        }
        for pointer in &self.remove {
            let (holder, field) = pointer.rsplit_once('/').unwrap();
            let removed = document.pointer_mut(holder).unwrap().as_object_mut().unwrap().remove(field);
            assert!(removed.is_some(), "{}: there is no {pointer} to remove", self.case);
        }
        document
    }
}

fn wrongly_judged<Document: DeserializeOwned>(as_specified: &str, cases: &str) -> Vec<String> {
    let cases: Vec<ChangedDocument> = serde_json::from_str(cases).unwrap();
    let cases: Vec<ChangedDocument> = cases.into_iter().filter(|case| case.link.is_none()).collect();
    assert!(cases.iter().any(|case| case.is_accepted) && cases.iter().any(|case| !case.is_accepted));
    cases
        .iter()
        .filter(|case| serde_json::from_value::<Document>(case.applied_to(as_specified)).is_ok() != case.is_accepted)
        .map(|case| case.case.clone())
        .collect()
}

#[test]
fn every_shared_invitation_case_is_accepted_or_refused_as_the_fixture_says() {
    assert_eq!(wrongly_judged::<Invitation>(INVITATION_AS_SPECIFIED, INVITATION_CASES), Vec::<String>::new());
}

#[test]
fn every_shared_invitation_case_that_is_refused_says_why_and_every_accepted_one_does_not() {
    let cases: Vec<ChangedDocument> = serde_json::from_str(INVITATION_CASES).unwrap();
    let saying_wrongly = cases.iter().filter(|case| case.refusal.is_some() == case.is_accepted);
    assert_eq!(saying_wrongly.map(|case| case.case.clone()).collect::<Vec<_>>(), Vec::<String>::new());
}

#[test]
fn every_shared_report_case_is_accepted_or_refused_as_the_fixture_says() {
    assert_eq!(wrongly_judged::<SessionReport>(REPORT_AS_SPECIFIED, REPORT_CASES), Vec::<String>::new());
}
