// SPDX-License-Identifier: AGPL-3.0-only
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a test that cannot go on fails there and then")]
#![cfg(not(windows))]
mod common;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::{ClockWhoseEveryReadingOfTheMachineTakes, INVITATION};
use sapiens_domain::base64url;
use sapiens_windows::host::{Console, Desktop, Host, Outcome};
use sapiens_windows::{console_wording, report_wording, sealed_report};

type WhatHappened = Rc<RefCell<Vec<String>>>;

struct ConsoleThatIsTold {
    happened: WhatHappened,
    answers: VecDeque<&'static str>,
    typed_but_not_yet_read: VecDeque<&'static str>,
    looks_for_typed_lines: usize,
    types_the_word_that_ends_at_the_look: Option<usize>,
    typed_after_the_word_that_ends: Vec<&'static str>,
    can_no_longer_be_typed_in_from_the_look: Option<usize>,
    is_asked_to_close_at_the_look: Option<usize>,
}

impl Console for ConsoleThatIsTold {
    fn say(&mut self, words: &str) {
        self.happened.borrow_mut().push(format!("said: {words}"));
    }

    fn ask(&mut self, question: &str) -> Option<String> {
        self.happened.borrow_mut().push(format!("asked: {question}"));
        self.typed_but_not_yet_read.pop_front().or_else(|| self.answers.pop_front()).map(str::to_string)
    }

    fn lines_typed_since_it_last_answered(&mut self) -> Vec<String> {
        self.looks_for_typed_lines += 1;
        let mut lines: Vec<String> = self.typed_but_not_yet_read.drain(..).map(str::to_string).collect();
        if Some(self.looks_for_typed_lines) == self.types_the_word_that_ends_at_the_look {
            lines.extend(["something else".to_string(), " End ".to_string()]);
            self.typed_but_not_yet_read.extend(self.typed_after_the_word_that_ends.drain(..));
        } else {
            lines.push("not the word".to_string());
        }
        lines
    }

    fn can_be_typed_in(&self) -> bool {
        self.can_no_longer_be_typed_in_from_the_look.is_none_or(|look| self.looks_for_typed_lines < look)
    }

    fn was_asked_to_close(&self) -> bool {
        self.is_asked_to_close_at_the_look.is_some_and(|look| self.looks_for_typed_lines >= look)
    }
}

struct DesktopThatIsTold {
    happened: WhatHappened,
    opens_a_draft: bool,
}

impl Desktop for DesktopThatIsTold {
    fn open_a_draft(&mut self, mail_link: &str) -> bool {
        self.happened.borrow_mut().push(format!("was asked to open a draft: {mail_link}"));
        self.opens_a_draft
    }

    fn show_in_its_folder(&mut self, file: &Path) {
        let is_saved = file.is_file();
        self.happened.borrow_mut().push(format!("showed, saved already ({is_saved}): {}", file.display()));
    }
}

struct Sitting {
    answers: Vec<&'static str>,
    types_the_word_that_ends_at_the_look: Option<usize>,
    typed_after_the_word_that_ends: Vec<&'static str>,
    can_no_longer_be_typed_in_from_the_look: Option<usize>,
    is_asked_to_close_at_the_look: Option<usize>,
    opens_a_draft: bool,
    folders_to_save_in: Vec<PathBuf>,
    site_address: Option<&'static str>,
    build: Option<&'static str>,
}

impl Sitting {
    fn of_a_candidate_who_agrees_and_ends_it(folders_to_save_in: Vec<PathBuf>) -> Self {
        Sitting {
            answers: vec!["yes"],
            types_the_word_that_ends_at_the_look: Some(3),
            typed_after_the_word_that_ends: Vec::new(),
            can_no_longer_be_typed_in_from_the_look: None,
            is_asked_to_close_at_the_look: None,
            opens_a_draft: true,
            folders_to_save_in,
            site_address: Some("https://sapiens.example"),
            build: Some("7"),
        }
    }

    fn of_a_candidate_who_answers(answers: Vec<&'static str>) -> Self {
        Sitting { answers, ..Sitting::of_a_candidate_who_agrees_and_ends_it(Vec::new()) }
    }

    fn run_from(self, link: Option<&str>) -> (Outcome, Vec<String>) {
        let happened = WhatHappened::default();
        let outcome = Host {
            console: &mut ConsoleThatIsTold {
                happened: Rc::clone(&happened),
                answers: self.answers.into(),
                typed_but_not_yet_read: VecDeque::new(),
                looks_for_typed_lines: 0,
                types_the_word_that_ends_at_the_look: self.types_the_word_that_ends_at_the_look,
                typed_after_the_word_that_ends: self.typed_after_the_word_that_ends,
                can_no_longer_be_typed_in_from_the_look: self.can_no_longer_be_typed_in_from_the_look,
                is_asked_to_close_at_the_look: self.is_asked_to_close_at_the_look,
            },
            clock: &mut ClockWhoseEveryReadingOfTheMachineTakes::no_time(),
            desktop: &mut DesktopThatIsTold { happened: Rc::clone(&happened), opens_a_draft: self.opens_a_draft },
            poller: &mut sapiens_windows::poller(),
            folders_to_save_in: self.folders_to_save_in,
            site_address: self.site_address,
            build: self.build,
        }
        .run_from_the_link(link);
        let happened = happened.borrow().clone();
        (outcome, happened)
    }
}

fn link_carrying(invitation_as_json: &str) -> String {
    format!("sapiens://invite/{}", base64url::encode(invitation_as_json.as_bytes()))
}

fn link() -> String {
    link_carrying(INVITATION)
}

fn folder_for_a_test(named: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("sapiens-host-{named}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::remove_file(&folder);
    folder
}

fn place_of(happening_that_starts: &str, happened: &[String]) -> usize {
    happened
        .iter()
        .position(|happening| happening.starts_with(happening_that_starts))
        .unwrap_or_else(|| panic!("{happening_that_starts:?} did not happen in {happened:#?}"))
}

fn has_happened(happening_that_starts: &str, happened: &[String]) -> bool {
    happened.iter().any(|happening| happening.starts_with(happening_that_starts))
}

#[test]
fn opened_without_a_link_it_says_how_to_open_it_and_starts_nothing() {
    let (outcome, happened) = Sitting::of_a_candidate_who_answers(vec!["yes"]).run_from(None);
    assert_eq!(outcome, Outcome::NoSessionWasStarted);
    assert_eq!(happened, [format!("said: {}", console_wording::HOW_TO_OPEN_IT_WITH_A_LINK)]);
}

#[test]
fn a_link_that_carries_no_invitation_is_refused_with_what_is_wrong_and_nothing_is_asked() {
    let (outcome, happened) =
        Sitting::of_a_candidate_who_answers(vec!["yes"]).run_from(Some("https://sapiens.example/"));
    assert_eq!(outcome, Outcome::NoSessionWasStarted);
    assert_eq!(
        happened,
        [
            format!("said: {}", console_wording::THE_INVITATION_COULD_NOT_BE_READ),
            "said:   the link is not an invitation link".to_string()
        ]
    );
}

#[test]
fn an_invitation_whose_report_key_is_no_point_on_the_curve_is_refused_before_anything_is_agreed_to() {
    let off_the_curve = base64url::encode(&[&[4u8][..], &[1u8; 64]].concat());
    let mut fields: serde_json::Value = serde_json::from_str(INVITATION).unwrap();
    fields["reportKey"] = serde_json::json!(off_the_curve);
    let link = link_carrying(&fields.to_string());
    assert!(sapiens_ffi::documents::invitation_from_link(&link).is_ok(), "the format alone does not refuse it");

    let (outcome, happened) = Sitting::of_a_candidate_who_answers(vec!["yes"]).run_from(Some(&link));
    assert_eq!(outcome, Outcome::NoSessionWasStarted);
    assert_eq!(
        happened,
        [
            format!("said: {}", console_wording::THE_INVITATION_COULD_NOT_BE_READ),
            format!(
                "said:   {}",
                console_wording::why_no_report_can_be_sealed(sealed_report::SealRefusal::ReportKeyIsNoPointOnTheCurve)
            )
        ]
    );
}

#[test]
fn a_build_that_cannot_be_stated_in_a_report_starts_no_session() {
    let sitting = Sitting { build: Some("not a build"), ..Sitting::of_a_candidate_who_answers(vec!["yes"]) };
    let (outcome, happened) = sitting.run_from(Some(&link()));
    assert_eq!(outcome, Outcome::NoSessionWasStarted);
    assert!(!has_happened("asked: ", &happened), "{happened:#?}");
}

#[test]
fn anything_but_the_word_that_agrees_leaves_and_nothing_is_observed() {
    for answers in [vec!["no"], vec![""], vec!["yes please"], vec![]] {
        let (outcome, happened) = Sitting::of_a_candidate_who_answers(answers).run_from(Some(&link()));
        assert_eq!(outcome, Outcome::NothingWasObserved);
        assert_eq!(happened.len(), 3, "{happened:#?}");
        assert!(happened[0].starts_with("said: Dana Okafor at Northwind is asking you to run Sapiens."));
        assert_eq!(happened[1], format!("asked: {}", console_wording::question_that_starts_the_session()));
        assert_eq!(happened[2], format!("said: {}", console_wording::NOTHING_WAS_OBSERVED));
    }
}

#[test]
fn a_candidate_who_agrees_and_types_the_word_that_ends_it_gets_the_report_saved_and_then_a_draft_to_send_it() {
    let folder = folder_for_a_test("whole-sitting");
    let sitting =
        Sitting { answers: vec![" YES "], ..Sitting::of_a_candidate_who_agrees_and_ends_it(vec![folder.clone()]) };
    let (outcome, happened) = sitting.run_from(Some(&link()));

    let file = folder.join("Senior engineer interview 2026-12-04.sapiens");
    assert_eq!(outcome, Outcome::ReportSaved(file.clone()));
    let sealed = std::fs::read(&file).unwrap();
    assert_eq!(&sealed[..sealed_report::MARKER_OF_A_SEALED_REPORT.len()], sealed_report::MARKER_OF_A_SEALED_REPORT);

    let in_order = [
        "said: Dana Okafor at Northwind is asking you to run Sapiens.",
        "asked: Type yes and press Enter to agree and start the session now",
        "said: The session is running. It ends at 10:45 UTC, or when you type end and press Enter.",
        "said: Not covered right now. The report says what was not covered, and for how long.",
        "said:   Network connections: ",
        "said: The session has ended. From 10:00 to 10:00 (UTC). 3s observed. You ended it.",
        "said: The report is sealed so that only Dana Okafor can open it.",
        "said: Saved as ",
        "was asked to open a draft: mailto:dana.okafor@northwind.example?subject=Sapiens%20report",
        "showed, saved already (true): ",
        "said: An email to dana.okafor@northwind.example was opened. Attach the saved file to it, then press Send",
    ];
    let places: Vec<usize> = in_order.iter().map(|happening| place_of(happening, &happened)).collect();
    assert!(places.is_sorted(), "{places:?} in {happened:#?}");
    assert_eq!(happened[place_of("said: Saved as ", &happened)], format!("said: Saved as {}", file.display()));
    let not_covered_over_the_session = format!("said: {}", report_wording::NOT_COVERED);
    let heading = happened.iter().position(|happening| *happening == not_covered_over_the_session).unwrap();
    assert!(happened[heading + 1].starts_with("said:   Network connections: "), "{happened:#?}");
    assert!(place_of("said: The session has ended.", &happened) < heading);
    assert!(heading < place_of("said: The report is sealed", &happened));
    let draft = &happened[place_of("was asked to open a draft: ", &happened)];
    assert!(draft.contains("Senior%20engineer%20interview%202026-12-04.sapiens"), "{draft}");
    assert!(draft.contains("https%3A%2F%2Fsapiens.example%2Freport%2F"), "{draft}");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn when_no_draft_could_be_opened_the_candidate_is_told_how_to_send_it_by_hand() {
    let folder = folder_for_a_test("no-draft");
    let sitting = Sitting {
        opens_a_draft: false,
        site_address: None,
        ..Sitting::of_a_candidate_who_agrees_and_ends_it(vec![folder.clone()])
    };
    let (outcome, happened) = sitting.run_from(Some(&link()));
    assert!(matches!(outcome, Outcome::ReportSaved(_)));
    assert!(has_happened(
        "said: Attach the saved file to an email to dana.okafor@northwind.example yourself.",
        &happened
    ));
    let draft = &happened[place_of("was asked to open a draft: ", &happened)];
    assert!(draft.contains("open%20Sapiens%27%20report%20page"), "{draft}");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_report_that_cannot_be_saved_in_one_folder_is_kept_and_saved_in_the_next() {
    let cannot_hold_it = folder_for_a_test("a-file-in-the-way");
    std::fs::write(&cannot_hold_it, b"a file where the folder would be").unwrap();
    let next = folder_for_a_test("the-next-folder");
    let sitting = Sitting::of_a_candidate_who_agrees_and_ends_it(vec![cannot_hold_it.clone(), next.clone()]);
    let (outcome, happened) = sitting.run_from(Some(&link()));

    assert_eq!(outcome, Outcome::ReportSaved(next.join("Senior engineer interview 2026-12-04.sapiens")));
    let said_why =
        place_of(&format!("said: The report could not be saved in {}. ", cannot_hold_it.display()), &happened);
    assert!(said_why < place_of("said: Saved as ", &happened));
    assert!(!has_happened("asked: Sapiens still holds the report.", &happened));
    std::fs::remove_file(cannot_hold_it).unwrap();
    std::fs::remove_dir_all(next).unwrap();
}

#[test]
fn when_no_folder_takes_the_report_the_candidate_is_asked_for_one_until_it_is_saved() {
    let cannot_hold_it = folder_for_a_test("another-file-in-the-way");
    std::fs::write(&cannot_hold_it, b"a file where the folder would be").unwrap();
    let named_by_the_candidate = folder_for_a_test("named-by-the-candidate");
    let in_the_way: &'static str = cannot_hold_it.to_string_lossy().into_owned().leak();
    let quoted: &'static str = format!(" \"{}\" ", named_by_the_candidate.display()).leak();
    let sitting = Sitting {
        answers: vec!["yes", in_the_way, quoted],
        ..Sitting::of_a_candidate_who_agrees_and_ends_it(vec![cannot_hold_it.clone()])
    };
    let (outcome, happened) = sitting.run_from(Some(&link()));

    assert_eq!(
        outcome,
        Outcome::ReportSaved(named_by_the_candidate.join("Senior engineer interview 2026-12-04.sapiens"))
    );
    let times_asked =
        happened.iter().filter(|happening| happening.starts_with("asked: Sapiens still holds the report.")).count();
    assert_eq!(times_asked, 2, "{happened:#?}");
    std::fs::remove_file(cannot_hold_it).unwrap();
    std::fs::remove_dir_all(named_by_the_candidate).unwrap();
}

#[test]
fn a_candidate_who_gives_the_report_up_by_its_word_is_told_it_was_not_saved_and_an_empty_line_gives_nothing_up() {
    for (answers, times_asked) in
        [(vec!["yes", " Discard "], 1), (vec!["yes", "", "  ", "discard"], 3), (vec!["yes"], 1)]
    {
        let sitting = Sitting { answers, ..Sitting::of_a_candidate_who_agrees_and_ends_it(Vec::new()) };
        let (outcome, happened) = sitting.run_from(Some(&link()));
        assert_eq!(outcome, Outcome::ReportNotSaved);
        assert_eq!(happened.last().unwrap(), &format!("said: {}", console_wording::THE_REPORT_WAS_NOT_SAVED));
        assert!(!has_happened("was asked to open a draft: ", &happened));
        let asked =
            happened.iter().filter(|happening| happening.starts_with("asked: Sapiens still holds the report.")).count();
        assert_eq!(asked, times_asked, "{happened:#?}");
    }
}

#[test]
fn lines_typed_before_the_question_for_a_folder_is_asked_do_not_answer_it() {
    let folder = folder_for_a_test("typed-after-the-question");
    let typed_after_the_question: &'static str = folder.to_string_lossy().into_owned().leak();
    let sitting = Sitting {
        answers: vec!["yes", typed_after_the_question],
        typed_after_the_word_that_ends: vec!["", "discard"],
        ..Sitting::of_a_candidate_who_agrees_and_ends_it(Vec::new())
    };
    let (outcome, happened) = sitting.run_from(Some(&link()));
    assert_eq!(
        outcome,
        Outcome::ReportSaved(folder.join("Senior engineer interview 2026-12-04.sapiens")),
        "{happened:#?}"
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_console_that_can_no_longer_be_typed_in_says_so_once_and_the_session_ends_on_schedule() {
    let folder = folder_for_a_test("typing-ended");
    let sitting = Sitting {
        types_the_word_that_ends_at_the_look: None,
        can_no_longer_be_typed_in_from_the_look: Some(2),
        ..Sitting::of_a_candidate_who_agrees_and_ends_it(vec![folder.clone()])
    };
    let (outcome, happened) = sitting.run_from(Some(&link()));
    assert_eq!(outcome, Outcome::ReportSaved(folder.join("Senior engineer interview 2026-12-04.sapiens")));
    let told = happened
        .iter()
        .filter(|happening| {
            happening.starts_with("said: Sapiens can no longer read what you type. The session ends at 10:45 UTC")
        })
        .count();
    assert_eq!(told, 1, "{happened:#?}");
    assert!(has_happened(
        "said: The session has ended. From 10:00 to 10:45 (UTC). 45m 00s observed. It ended on schedule.",
        &happened
    ));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_console_that_is_closed_ends_the_session_and_the_report_is_saved_with_nothing_asked_or_opened() {
    let cannot_hold_it = folder_for_a_test("in-the-way-while-closing");
    std::fs::write(&cannot_hold_it, b"a file where the folder would be").unwrap();
    let folder = folder_for_a_test("closing");
    let sitting = Sitting {
        types_the_word_that_ends_at_the_look: None,
        is_asked_to_close_at_the_look: Some(5),
        ..Sitting::of_a_candidate_who_agrees_and_ends_it(vec![cannot_hold_it.clone(), folder.clone()])
    };
    let (outcome, happened) = sitting.run_from(Some(&link()));

    assert_eq!(outcome, Outcome::ReportSaved(folder.join("Senior engineer interview 2026-12-04.sapiens")));
    let ended = &happened[place_of("said: The session has ended. From 10:00 to 10:00 (UTC). ", &happened)];
    assert!(ended.ends_with(" observed. You ended it."), "{ended}");
    assert!(!has_happened("was asked to open a draft: ", &happened), "{happened:#?}");
    assert!(!has_happened("showed", &happened), "{happened:#?}");
    assert!(!has_happened("asked: Sapiens still holds the report.", &happened));
    std::fs::remove_file(cannot_hold_it).unwrap();
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_console_that_is_closed_with_no_folder_left_gives_up_without_asking() {
    let sitting = Sitting {
        types_the_word_that_ends_at_the_look: None,
        is_asked_to_close_at_the_look: Some(2),
        ..Sitting::of_a_candidate_who_agrees_and_ends_it(Vec::new())
    };
    let (outcome, happened) = sitting.run_from(Some(&link()));
    assert_eq!(outcome, Outcome::ReportNotSaved);
    assert!(!has_happened("asked: Sapiens still holds the report.", &happened));
}
