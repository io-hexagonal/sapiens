// SPDX-License-Identifier: AGPL-3.0-only
use std::cell::RefCell;
use std::path::{Path, PathBuf};

use sapiens_application::Poller;
use sapiens_domain::{Invitation, ReportWriter, UtcTimestamp};
use sapiens_ffi::documents::invitation_from_link;

use crate::sealed_report::ReportSealer;
use crate::session::{Clock, ConcludedSession, SessionRefusal};
use crate::{consent, console_wording, report_file, report_mail, report_wording, session, this_build};

pub trait Console {
    fn say(&mut self, words: &str);

    fn ask(&mut self, question: &str) -> Option<String>;

    fn lines_typed_since_it_last_answered(&mut self) -> Vec<String>;

    fn can_be_typed_in(&self) -> bool;

    fn was_asked_to_close(&self) -> bool;
}

pub trait Desktop {
    fn open_a_draft(&mut self, mail_link: &str) -> bool;

    fn show_in_its_folder(&mut self, file: &Path);
}

#[expect(
    missing_debug_implementations,
    reason = "it holds the console, the clock and the ports, which are not printable"
)]
pub struct Host<'a> {
    pub console: &'a mut dyn Console,
    pub clock: &'a mut dyn Clock,
    pub desktop: &'a mut dyn Desktop,
    pub poller: &'a mut Poller,
    pub folders_to_save_in: Vec<PathBuf>,
    pub site_address: Option<&'a str>,
    pub build: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    NoSessionWasStarted,
    NothingWasObserved,
    ReportSaved(PathBuf),
    ReportNotSaved,
}

impl Host<'_> {
    pub fn run_from_the_link(mut self, link: Option<&str>) -> Outcome {
        let Some(link) = link else {
            self.console.say(console_wording::HOW_TO_OPEN_IT_WITH_A_LINK);
            return Outcome::NoSessionWasStarted;
        };
        let invitation = match invitation_from_link(link) {
            Ok(invitation) => invitation,
            Err(refusal) => return self.refuse_the_invitation(&refusal.problems),
        };
        let sealer = match ReportSealer::of(&invitation) {
            Ok(sealer) => sealer,
            Err(refusal) => {
                return self
                    .refuse_the_invitation(&[console_wording::why_no_report_can_be_sealed(refusal).to_string()]);
            }
        };
        let written_by = match this_build::written_by(self.build) {
            Ok(written_by) => written_by,
            Err(refusal) => {
                self.console.say(&console_wording::this_build_cannot_write_a_report(&refusal.to_string()));
                return Outcome::NoSessionWasStarted;
            }
        };

        if !self.is_agreed_to(&invitation) {
            self.console.say(console_wording::NOTHING_WAS_OBSERVED);
            return Outcome::NothingWasObserved;
        }
        let concluded = match self.run_the_session(&invitation, written_by) {
            Ok(concluded) => concluded,
            Err(refusal) => {
                self.console.say(&console_wording::why_the_session_left_no_report(&refusal));
                return Outcome::ReportNotSaved;
            }
        };
        self.console.say(&console_wording::the_session_has_ended(&concluded.session));
        for line in console_wording::what_was_not_covered(&concluded.not_covered) {
            self.console.say(&line);
        }

        let report_as_it_is_saved = match sealer.seal(&concluded.report_as_the_core_wrote_it) {
            Ok(report_as_it_is_saved) => report_as_it_is_saved,
            Err(refusal) => {
                self.console.say(console_wording::why_no_report_can_be_sealed(refusal));
                return Outcome::ReportNotSaved;
            }
        };
        let Some(file) = self.save(&report_as_it_is_saved, &invitation, &concluded) else {
            self.console.say(console_wording::THE_REPORT_WAS_NOT_SAVED);
            return Outcome::ReportNotSaved;
        };
        self.console.say(&report_wording::who_can_open_it(&invitation));
        self.console.say(&console_wording::saved_as(&file));
        if !self.console.was_asked_to_close() {
            self.offer_to_send(&invitation, &file);
        }
        Outcome::ReportSaved(file)
    }

    fn is_agreed_to(&mut self, invitation: &Invitation) -> bool {
        self.console.say(&format!("{}\n", consent::what_the_candidate_agrees_to(invitation)));
        let answer = self.console.ask(&console_wording::question_that_starts_the_session());
        answer.is_some_and(|answer| is_the_word(&answer, console_wording::WORD_THAT_AGREES))
    }

    fn run_the_session(
        &mut self,
        invitation: &Invitation,
        written_by: ReportWriter,
    ) -> Result<ConcludedSession, SessionRefusal> {
        let ends_at = UtcTimestamp::at_seconds_since_1970(
            self.clock.seconds_since_1970().saturating_add(invitation.seconds_a_session_lasts()),
        );
        self.console.say(&console_wording::the_session_is_running(&ends_at));
        let console = RefCell::new(&mut *self.console);
        let mut has_said_that_typing_can_no_longer_be_read = false;
        session::run(
            self.poller,
            invitation,
            written_by,
            self.clock,
            &mut || {
                let mut console = console.borrow_mut();
                let has_typed_the_word = console
                    .lines_typed_since_it_last_answered()
                    .iter()
                    .any(|line| is_the_word(line, console_wording::WORD_THAT_ENDS_THE_SESSION));
                if !console.can_be_typed_in() && !has_said_that_typing_can_no_longer_be_read {
                    console.say(&console_wording::typing_can_no_longer_be_read(&ends_at));
                    has_said_that_typing_can_no_longer_be_read = true;
                }
                has_typed_the_word || console.was_asked_to_close()
            },
            &mut |not_covered| {
                for line in console_wording::what_is_not_covered(not_covered) {
                    console.borrow_mut().say(&line);
                }
            },
        )
    }

    fn refuse_the_invitation(&mut self, problems: &[String]) -> Outcome {
        self.console.say(console_wording::THE_INVITATION_COULD_NOT_BE_READ);
        for problem in problems {
            self.console.say(&console_wording::a_problem(problem));
        }
        Outcome::NoSessionWasStarted
    }

    fn save(
        &mut self,
        report_as_it_is_saved: &[u8],
        invitation: &Invitation,
        concluded: &ConcludedSession,
    ) -> Option<PathBuf> {
        let mut folders_still_to_try = std::mem::take(&mut self.folders_to_save_in).into_iter();
        loop {
            let folder = match folders_still_to_try.next() {
                Some(folder) => folder,
                None => self.folder_the_candidate_names()?,
            };
            match report_file::save(report_as_it_is_saved, &folder, invitation.title(), &concluded.session.started_at) {
                Ok(file) => return Some(file),
                Err(reason) => {
                    self.console.say(&console_wording::it_could_not_be_saved_in(&folder, &reason.to_string()));
                }
            }
        }
    }

    fn folder_the_candidate_names(&mut self) -> Option<PathBuf> {
        self.console.lines_typed_since_it_last_answered();
        loop {
            if self.console.was_asked_to_close() {
                return None;
            }
            let answer = self.console.ask(&console_wording::question_for_another_folder())?;
            if is_the_word(&answer, console_wording::WORD_THAT_GIVES_UP_THE_REPORT) {
                return None;
            }
            let folder = answer.trim().trim_matches('"');
            if !folder.is_empty() {
                return Some(PathBuf::from(folder));
            }
        }
    }

    fn offer_to_send(&mut self, invitation: &Invitation, file: &Path) {
        let name = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let report_page = report_mail::report_page_on(self.site_address);
        let has_opened_a_draft =
            self.desktop.open_a_draft(&report_mail::draft_link(invitation, &name, report_page.as_deref()));
        self.desktop.show_in_its_folder(file);
        if has_opened_a_draft {
            self.console.say(&console_wording::a_draft_was_opened(invitation));
        } else {
            self.console.say(&report_wording::how_to_send_it_by_hand(invitation));
        }
    }
}

fn is_the_word(typed: &str, word: &str) -> bool {
    typed.trim().eq_ignore_ascii_case(word)
}
