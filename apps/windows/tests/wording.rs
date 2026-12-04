// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
mod common;

use common::{invitation_of, invitation_with};
use sapiens_domain::{EndedBy, Invitation, SessionSummary, UtcTimestamp};
use sapiens_ffi::documents::LinkRefusalReason;
use sapiens_windows::sealed_report::SealRefusal;
use sapiens_windows::session::SessionRefusal;
use sapiens_windows::{consent, console_wording, report_file, report_mail, report_wording};

const WORDING: &str = include_str!("../../../core/fixtures/wording/invitation.json");
const WORDING_OF_SENDING_THE_REPORT: &str = include_str!("../../../core/fixtures/wording/report-sending.json");

fn invitation_titled(title: &str) -> Invitation {
    invitation_with("title", serde_json::json!(title))
}

#[test]
fn what_the_candidate_agrees_to_is_said_in_the_words_the_site_and_the_mac_app_use() {
    const WHAT_THIS_HOST_DOES_NOT_READ_YET: [&str; 2] = [
        "Which camera and microphone devices are in use, and who provides them",
        "Which services apps contact, once you approve it with your password",
    ];
    let words: serde_json::Value = serde_json::from_str(WORDING).unwrap();
    let invitation = invitation_of(45);
    let every_line_said_anywhere: Vec<&str> =
        words["whatIsObserved"]["full"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
    for not_read in WHAT_THIS_HOST_DOES_NOT_READ_YET {
        assert!(every_line_said_anywhere.contains(&not_read), "{not_read:?} is no longer a line of the fixture");
        assert!(!consent::WHAT_IS_OBSERVED.contains(&not_read), "{not_read:?} is not read on Windows");
    }
    let said_anywhere_and_read_here: Vec<&str> =
        every_line_said_anywhere.into_iter().filter(|line| !WHAT_THIS_HOST_DOES_NOT_READ_YET.contains(line)).collect();
    assert_eq!(consent::WHAT_IS_OBSERVED.to_vec(), said_anywhere_and_read_here);
    assert_eq!(serde_json::json!(consent::WHAT_IS_NEVER_READ), words["whatIsNeverRead"]);
    assert_eq!(consent::how_the_report_travels(&invitation), words["howTheReportTravels"].as_str().unwrap());
    for (policy, in_words) in words["policyInWords"].as_object().unwrap() {
        let policy: sapiens_domain::Policy = serde_json::from_value(serde_json::json!(policy)).unwrap();
        assert_eq!(consent::policy_in_words(policy), in_words.as_str().unwrap());
    }
    let agreed_to = consent::what_the_candidate_agrees_to(&invitation);
    assert!(agreed_to.starts_with("Dana Okafor at Northwind is asking you to run Sapiens."));
    assert!(agreed_to.contains("It starts at 10:00 UTC on 4 December 2026 and can run for 45 minutes."));
    for not_read in WHAT_THIS_HOST_DOES_NOT_READ_YET {
        assert!(!agreed_to.contains(not_read), "{not_read:?} is listed as observed");
    }
    assert!(agreed_to.contains(consent::CONNECTIONS_ARE_NOT_OBSERVED_ON_WINDOWS));
    assert!(agreed_to.contains(consent::CAMERAS_AND_SOUND_INPUTS_ARE_NOT_READ_ON_WINDOWS));
    assert!(agreed_to.contains("Northwind's policy for this interview: AI tools are not allowed."));
}

#[test]
fn how_to_decline_is_said_in_the_words_the_site_and_the_mac_app_use() {
    let words: serde_json::Value = serde_json::from_str(WORDING).unwrap();
    assert_eq!(consent::how_to_decline(&invitation_of(45)), words["declineAdvice"].as_str().unwrap());
}

#[test]
fn a_refused_link_is_put_in_the_sites_words_except_what_is_wrong_with_a_link_that_carries_none() {
    let words: serde_json::Value = serde_json::from_str(WORDING).unwrap();
    let refusals = words["linkRefusals"].as_object().unwrap();
    let reasons = [
        LinkRefusalReason::Missing,
        LinkRefusalReason::Unreadable,
        LinkRefusalReason::UnknownVersion,
        LinkRefusalReason::Invalid,
    ];
    assert_eq!(refusals.len(), reasons.len());
    for reason in reasons {
        let name = serde_json::to_value(reason).unwrap();
        let in_the_sites_words = &refusals[name.as_str().unwrap()];
        assert_eq!(console_wording::what_to_do_about_the_link(reason), in_the_sites_words["whatToDo"], "{name}");
        if reason != LinkRefusalReason::Missing {
            assert_eq!(
                console_wording::what_is_wrong_with_the_link(reason),
                in_the_sites_words["whatIsWrong"],
                "{name}"
            );
        }
    }
    assert_eq!(
        console_wording::what_is_wrong_with_the_link(LinkRefusalReason::Missing),
        "The link that opened Sapiens did not carry an invitation."
    );
}

#[test]
fn what_the_candidate_is_told_about_the_ended_session_and_its_report_is_what_the_mac_app_says() {
    let words: serde_json::Value = serde_json::from_str(WORDING_OF_SENDING_THE_REPORT).unwrap();
    let invitation = invitation_of(45);
    let started_at = UtcTimestamp::try_from(words["startedAt"].as_str().unwrap()).unwrap();
    assert_eq!(words["forTheInvitationIn"], "core/fixtures/formats/invitation.json");
    assert_eq!(report_wording::how_it_ended(EndedBy::Schedule), words["howItEnded"]["schedule"]);
    assert_eq!(report_wording::how_it_ended(EndedBy::Candidate), words["howItEnded"]["candidate"]);
    assert_eq!(report_wording::who_can_open_it(&invitation), words["whoCanOpenIt"].as_str().unwrap());
    assert_eq!(report_wording::how_to_send_it_by_hand(&invitation), words["howToSendItByHand"].as_str().unwrap());
    assert_eq!(report_file::name(invitation.title(), &started_at), words["savedAs"].as_str().unwrap());
    let after_the_session = &words["afterTheSession"];
    let session_of_2m_20s = SessionSummary {
        started_at: started_at.clone(),
        ended_at: UtcTimestamp::try_from("2026-12-04T10:45:00Z").unwrap(),
        ended_by: EndedBy::Schedule,
        is_rehearsal: false,
        seconds_covered: 140,
    };
    assert_eq!(
        report_wording::observed_and_how_it_ended(&session_of_2m_20s),
        after_the_session["observedAndHowItEnded"]
    );
    assert_eq!(report_wording::EVERYTHING_WAS_COVERED, after_the_session["everythingWasCovered"]);
    assert_eq!(report_wording::NOT_COVERED, after_the_session["notCovered"]);
    assert_eq!(
        console_wording::the_session_has_ended(&session_of_2m_20s),
        "The session has ended. From 10:02 to 10:45 (UTC). 2m 20s observed. It ended on schedule."
    );
    for title_and_name in [&words["aTitleWithWhatAFileNameCannotHold"], &words["aTitleThatStartsWithADot"]] {
        assert_eq!(
            report_file::name(title_and_name["title"].as_str().unwrap(), &started_at),
            title_and_name["savedAs"].as_str().unwrap()
        );
    }
    let second_of_the_same_day = &words["aSecondReportOfTheSameDay"];
    assert_eq!(
        report_file::name_at_its_place(
            invitation.title(),
            &started_at,
            usize::try_from(second_of_the_same_day["placeAmongReportsOfTheSameName"].as_u64().unwrap()).unwrap()
        ),
        second_of_the_same_day["savedAs"].as_str().unwrap()
    );
}

#[test]
fn the_mail_that_carries_the_report_names_its_file_without_saying_a_draft_that_cannot_attach_it_has_it_attached() {
    let words: serde_json::Value = serde_json::from_str(WORDING_OF_SENDING_THE_REPORT).unwrap();
    let invitation = invitation_of(45);
    let saved_as = words["savedAs"].as_str().unwrap();
    assert_eq!(report_mail::subject(&invitation), words["mail"]["subject"].as_str().unwrap());
    assert_eq!(
        report_mail::body(
            &invitation,
            saved_as,
            report_mail::report_page_on(Some("https://sapiens.example")).as_deref()
        ),
        words["mail"]["bodyOfADraftThatCannotAttachTheFile"].as_str().unwrap()
    );
    assert_eq!(
        report_mail::body(&invitation, saved_as, None),
        words["mail"]["bodyOfAHostBuiltWithoutTheAddressOfThePage"].as_str().unwrap()
    );
    for body in [
        report_mail::body(&invitation, saved_as, Some("https://sapiens.example/report/")),
        report_mail::body(&invitation, saved_as, None),
    ] {
        assert!(!body.contains("attached"), "{body}");
    }
    let on_one_line = &words["aTitleIsPutOnOneLine"];
    assert_eq!(
        report_mail::subject(&invitation_titled(on_one_line["title"].as_str().unwrap())),
        on_one_line["subject"].as_str().unwrap()
    );
}

#[test]
fn the_mail_draft_is_addressed_to_the_interviewer_and_parts_its_paragraphs_as_mail_does() {
    let invitation = invitation_of(45);
    let link = report_mail::draft_link(&invitation, "Interview 2026-12-04.sapiens", None);
    assert!(link.starts_with(
        "mailto:dana.okafor@northwind.example?subject=Sapiens%20report%3A%20Senior%20engineer%20interview&body="
    ));
    assert!(link.contains("%0D%0A%0D%0A"), "paragraphs are parted by the line endings of mail");
    assert!(!link.contains(' ') && !link.contains('\n'));
}

#[test]
fn the_report_page_is_the_page_report_on_the_site_the_host_was_built_with() {
    let words: serde_json::Value = serde_json::from_str(WORDING_OF_SENDING_THE_REPORT).unwrap();
    for site in ["https://sapiens.example", "https://sapiens.example/"] {
        assert_eq!(report_mail::report_page_on(Some(site)).as_deref(), words["reportPage"].as_str());
    }
    assert_eq!(
        report_mail::report_page_on(Some("https://example.github.io/sapiens")).as_deref(),
        Some("https://example.github.io/sapiens/report/")
    );
    assert_eq!(report_mail::report_page_on(None), None);
}

#[test]
fn every_refusal_is_said_to_the_candidate_in_a_sentence_of_the_console_wording() {
    assert_eq!(
        console_wording::why_no_report_can_be_sealed(SealRefusal::ReportKeyIsNoPointOnTheCurve),
        "The invitation's report key is not a point on the curve, so no report can be sealed to it."
    );
    assert_eq!(
        console_wording::why_no_report_can_be_sealed(SealRefusal::CouldNotBeSealed),
        "The report could not be sealed."
    );
    assert_eq!(
        console_wording::why_the_session_left_no_report(&SessionRefusal::NotConcluded("No session was begun.".into())),
        "The session ended without a report. No session was begun."
    );
    assert!(console_wording::question_for_another_folder().contains(console_wording::WORD_THAT_GIVES_UP_THE_REPORT));
}
