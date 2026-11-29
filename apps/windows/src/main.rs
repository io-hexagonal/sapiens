// SPDX-License-Identifier: AGPL-3.0-only
#![forbid(unsafe_code)]

use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use sapiens_domain::{BlindSpot, EndedBy, Invitation};
use sapiens_ffi::invitation_from_link;
use sapiens_windows::session::{ends_at, run, Clock};
use sapiens_windows::{consent, open_on_this_computer, report_file, report_mail, sealed_report, utc};

const WORD_THAT_AGREES: &str = "yes";
const WORD_THAT_ENDS_THE_SESSION: &str = "end";
const ADDRESS_OF_THE_REPORT_PAGE: Option<&str> = option_env!("SAPIENS_REPORT_PAGE");

struct ClockOfThisComputer;

impl Clock for ClockOfThisComputer {
    fn seconds_since_1970(&self) -> u64 {
        utc::seconds_since_1970_now()
    }

    fn wait_a_second(&mut self) {
        sleep(Duration::from_secs(1));
    }
}

fn main() -> ExitCode {
    let Some(link) = std::env::args().nth(1) else {
        println!("Open Sapiens with your invitation link: sapiens-windows <the link you were sent>");
        return ExitCode::FAILURE;
    };
    let invitation = match invitation_from_link(&link) {
        Ok(invitation) => invitation,
        Err(refusal) => {
            println!("This invitation could not be read. Ask for a new link.");
            for problem in &refusal.problems {
                println!("  {problem}");
            }
            return ExitCode::FAILURE;
        }
    };

    println!("{}\n", consent::what_the_candidate_agrees_to(&invitation));
    if !typed(
        &format!(
            "Type {WORD_THAT_AGREES} and press Enter to agree and start the session now, or anything else to leave: "
        ),
        WORD_THAT_AGREES,
    ) {
        println!("Nothing was observed.");
        return ExitCode::SUCCESS;
    }

    match run_and_save(&invitation) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            println!("{reason}");
            ExitCode::FAILURE
        }
    }
}

fn run_and_save(invitation: &Invitation) -> Result<(), Box<dyn std::error::Error>> {
    let mut clock = ClockOfThisComputer;
    println!(
        "The session is running. It ends at {}, or when you type {WORD_THAT_ENDS_THE_SESSION} and press Enter.",
        utc::time_of_day(ends_at(invitation, clock.seconds_since_1970()))
    );
    let was_ended_by_the_candidate = listen_for_the_word_that_ends_it();
    let concluded = run(
        &mut sapiens_windows::poller(),
        invitation,
        &mut clock,
        &|| was_ended_by_the_candidate.load(Ordering::Relaxed),
        &mut say_what_is_not_covered,
    )?;
    println!(
        "The session has ended. {}",
        match concluded.ended_by {
            EndedBy::Schedule => "It ended on schedule.",
            EndedBy::Candidate => "You ended it.",
        }
    );

    let sealed = sealed_report::seal(&concluded.report_as_the_core_wrote_it, invitation)?;
    let name = report_file::name(invitation.title(), &concluded.started_at);
    let file = report_file::save(&sealed, &report_file::folder(), &name)?;
    println!(
        "The report is sealed so that only {} can open it. You cannot read it, and a changed file does not open.",
        invitation.interviewer()
    );
    println!("Saved as {}", file.display());

    let email = invitation.interviewer_email().as_str();
    let has_opened_a_draft =
        open_on_this_computer::draft(&report_mail::draft_link(invitation, &name, ADDRESS_OF_THE_REPORT_PAGE));
    open_on_this_computer::folder_showing(&file);
    if has_opened_a_draft {
        println!("An email to {email} was opened. Attach the saved file to it, then press Send there.");
    } else {
        println!("Attach the saved file to an email to {email} yourself.");
    }
    Ok(())
}

fn say_what_is_not_covered(not_covered: &[BlindSpot]) {
    if not_covered.is_empty() {
        println!("Everything Sapiens observes is covered right now.");
        return;
    }
    println!("Not covered right now. The report says what was not covered, and for how long.");
    for spot in not_covered {
        println!("  {}: {}", spot.what, spot.detail);
    }
}

fn typed(question: &str, word: &str) -> bool {
    print!("{question}");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer).is_ok() && answer.trim().eq_ignore_ascii_case(word)
}

fn listen_for_the_word_that_ends_it() -> Arc<AtomicBool> {
    let was_typed = Arc::new(AtomicBool::new(false));
    let heard = Arc::clone(&was_typed);
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            if line.is_ok_and(|line| line.trim().eq_ignore_ascii_case(WORD_THAT_ENDS_THE_SESSION)) {
                heard.store(true, Ordering::Relaxed);
                return;
            }
        }
    });
    was_typed
}
