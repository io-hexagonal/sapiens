// SPDX-License-Identifier: AGPL-3.0-only
use crate::evidence::{AiFinding, Level};
use crate::evidence_line::EvidenceLine;
use crate::provenance::{Provenance, Signature};
use crate::signatures::ServiceKind;
use crate::wording::short_duration;

use super::family::{Relative, Tie};
use super::history::History;

const HIDING_HOLD_SECONDS: u32 = 10;
const LISTENING_HOLD_SECONDS: u32 = 10;
const REACTION_HOLD_SECONDS: u32 = 30;
const HIDING_WHILE_FOLLOWING_HOLD_SECONDS: u32 = 30;
const A_WHILE_AGO_SECONDS: u64 = 60;

pub(super) struct Subject<'a> {
    pub seen: &'a History,
    pub origin: &'a Provenance,
    pub relatives: &'a [Relative<'a>],
}

pub(super) struct Session<'a> {
    pub seconds_observed: u64,
    pub local_model_runtimes: &'a [&'a str],
    pub read: Read,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Read {
    WhileTheSessionRuns,
    AfterTheSessionEnded,
}

struct Traits {
    uses_ai: bool,
    hides_on_screen: bool,
    hides_around_ai: bool,
    keeps_hidden_windows_off_screen: bool,
    listens: bool,
    reacts: bool,
    hides_while_following: bool,
}

impl Traits {
    fn of(seen: &History) -> Traits {
        let is_ai_by_name = seen.is_named_assistant || seen.is_named_local_runtime;
        let hides_on_screen = seen.hidden_on_screen_seconds >= HIDING_HOLD_SECONDS;
        Traits {
            uses_ai: is_ai_by_name || !seen.ai_services.is_empty(),
            hides_on_screen,
            hides_around_ai: hides_on_screen && (is_ai_by_name || seen.hid_around_ai_contact),
            keeps_hidden_windows_off_screen: seen.hidden_off_screen_seconds >= HIDING_HOLD_SECONDS,
            listens: seen.listening_seconds >= LISTENING_HOLD_SECONDS,
            reacts: seen.reacting_seconds >= REACTION_HOLD_SECONDS,
            hides_while_following: seen.hidden_while_following_seconds >= HIDING_WHILE_FOLLOWING_HOLD_SECONDS,
        }
    }

    fn follows(&self) -> bool {
        self.listens || self.reacts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReasonForACloserLook {
    AiWithHiddenWindowsOffScreen,
    AiFromAProgramNeverSeen,
    HidingAndFollowingWithNoAiSeen,
}

fn verdict(subject: &Subject) -> Option<(Level, Option<ReasonForACloserLook>)> {
    let own = Traits::of(subject.seen);
    let family: Vec<Traits> = subject.relatives.iter().map(|relative| Traits::of(relative.seen)).collect();
    let a_relative = |test: fn(&Traits) -> bool| family.iter().any(test);

    let is_hidden_assistant = own.hides_around_ai
        || (own.hides_on_screen && a_relative(|relative| relative.uses_ai))
        || (own.uses_ai && a_relative(|relative| relative.hides_on_screen));
    if is_hidden_assistant {
        return Some((Level::HiddenAssistant, None));
    }
    if own.uses_ai {
        let stands_alone = subject.origin.launcher.is_none() && subject.relatives.is_empty();
        let was_never_seen = subject.seen.shown_seconds == 0 && subject.seen.unseen_ai_seconds > 0;
        return Some(if own.keeps_hidden_windows_off_screen {
            (Level::Suspected, Some(ReasonForACloserLook::AiWithHiddenWindowsOffScreen))
        } else if stands_alone && was_never_seen && own.follows() {
            (Level::Suspected, Some(ReasonForACloserLook::AiFromAProgramNeverSeen))
        } else {
            (Level::AiUse, None)
        });
    }
    let hides_and_follows = own.hides_while_following || (own.hides_on_screen && a_relative(Traits::follows));
    (hides_and_follows && subject.origin.is_out_of_the_ordinary())
        .then_some((Level::Suspected, Some(ReasonForACloserLook::HidingAndFollowingWithNoAiSeen)))
}

pub(super) fn judge(subject: &Subject, session: &Session) -> Option<AiFinding> {
    let (level, reason_for_a_closer_look) = verdict(subject)?;
    let mut evidence = what_was_seen(subject.seen, session);
    evidence.extend(subject.relatives.iter().flat_map(what_a_relative_did));
    if subject.relatives.iter().all(|relative| relative.tie != Tie::StartedIt) {
        let launcher = subject.origin.launcher.as_ref();
        evidence.extend(launcher.map(|launcher| EvidenceLine::stating(format!("Was started by {launcher}"))));
    }
    if reason_for_a_closer_look == Some(ReasonForACloserLook::HidingAndFollowingWithNoAiSeen) {
        evidence.extend(why_no_ai_was_seen(subject.seen, session.local_model_runtimes));
    }
    if level != Level::AiUse {
        evidence.extend(where_it_comes_from(subject.origin, session.read));
    }
    Some(AiFinding::new(level, evidence))
}

fn what_was_seen(seen: &History, session: &Session) -> Vec<EvidenceLine> {
    let mut lines: Vec<EvidenceLine> = Vec::new();
    if seen.is_named_assistant {
        lines.push(EvidenceLine::stating("Carried the name of a known interview assistant"));
    }
    if seen.is_named_local_runtime {
        lines.push(EvidenceLine::stating(
            "Carried the name of a program that runs AI models on this computer, where answers need no connection \
             to a listed service",
        ));
    }
    if !seen.ai_services.is_empty() {
        lines.push(EvidenceLine::stating("Contacted listed AI services").measured(service_names(seen, |_| true)));
        lines.extend(how_many_connections_it_opened(seen, session.read));
    }
    if seen.hidden_on_screen_seconds > 0 {
        let line = EvidenceLine::stating("Had windows that screen capture cannot see");
        lines.push(line.lasting(seen.hidden_on_screen_seconds));
        lines.extend(when_it_last_hid_on_screen(seen, session));
    }
    if seen.hidden_off_screen_seconds > 0 {
        let line = EvidenceLine::stating("Had windows that screen capture cannot see which were not on screen");
        lines.push(line.lasting(seen.hidden_off_screen_seconds));
    }
    if seen.unseen_ai_seconds > 0 && seen.shown_seconds == 0 {
        lines.push(EvidenceLine::stating("Had no window of its own on screen that screen capture can see"));
    }
    if seen.listening_seconds > 0 {
        lines.extend(how_it_listened(seen));
    }
    if seen.reacting_seconds >= REACTION_HOLD_SECONDS {
        let line = EvidenceLine::stating("Its activity rose just after typing or clicking in other apps");
        lines.push(line.lasting(seen.reacting_seconds));
    }
    lines
}

fn how_many_connections_it_opened(seen: &History, read: Read) -> Option<EvidenceLine> {
    let line = EvidenceLine::stating("Opened connections to listed AI services");
    match read {
        Read::WhileTheSessionRuns => {
            let in_the_last_minute =
                seen.recent().iter().map(|sample| sample.ai_connections).fold(0, u32::saturating_add);
            (in_the_last_minute > 0).then(|| line.measured(format!("{in_the_last_minute} in the last minute")))
        }
        Read::AfterTheSessionEnded => (seen.ai_connections > 0).then(|| line.counted(seen.ai_connections)),
    }
}

fn when_it_last_hid_on_screen(seen: &History, session: &Session) -> Option<EvidenceLine> {
    let seconds_since = seen.last_hidden_at_second.map_or(0, |at| session.seconds_observed.saturating_sub(at));
    if seconds_since <= A_WHILE_AGO_SECONDS {
        return None;
    }
    let how_long = short_duration(u32::try_from(seconds_since).unwrap_or(u32::MAX));
    let counted_back_from = match session.read {
        Read::WhileTheSessionRuns => "ago",
        Read::AfterTheSessionEnded => "before the end",
    };
    let line = EvidenceLine::stating("Windows that screen capture cannot see were last on screen");
    Some(line.measured(format!("{how_long} {counted_back_from}")))
}

fn how_it_listened(seen: &History) -> Vec<EvidenceLine> {
    let speech_services = service_names(seen, |kind| kind == ServiceKind::SpeechToText);
    if speech_services.is_empty() {
        return vec![EvidenceLine::stating("Used the microphone").lasting(seen.listening_seconds)];
    }
    vec![
        EvidenceLine::stating("Used the microphone, and contacted a speech-to-text service")
            .lasting(seen.listening_seconds),
        EvidenceLine::stating("Contacted listed speech-to-text services").measured(speech_services),
    ]
}

fn what_a_relative_did(relative: &Relative) -> Vec<EvidenceLine> {
    let tie = match relative.tie {
        Tie::StartedIt => format!("Was started by {}", relative.name),
        Tie::StartedByIt => format!("Started {}", relative.name),
    };
    let deeds = what_bears_on_ai_in(relative.seen);
    if deeds.is_empty() {
        return vec![EvidenceLine::stating(tie)];
    }
    deeds
        .into_iter()
        .map(|deed| EvidenceLine { seen: format!("{tie}, which {}", deed.seen), measure: deed.measure })
        .collect()
}

fn what_bears_on_ai_in(seen: &History) -> Vec<EvidenceLine> {
    let traits = Traits::of(seen);
    let mut deeds: Vec<EvidenceLine> = Vec::new();
    if seen.is_named_assistant {
        deeds.push(EvidenceLine::stating("carried the name of a known interview assistant"));
    }
    if seen.is_named_local_runtime {
        deeds.push(EvidenceLine::stating("carried the name of a program that runs AI models on this computer"));
    }
    if !seen.ai_services.is_empty() {
        deeds.push(EvidenceLine::stating("contacted listed AI services").measured(service_names(seen, |_| true)));
    }
    if traits.hides_on_screen {
        let deed = EvidenceLine::stating("had windows that screen capture cannot see");
        deeds.push(deed.lasting(seen.hidden_on_screen_seconds));
    }
    if traits.listens {
        deeds.push(EvidenceLine::stating("used the microphone").lasting(seen.listening_seconds));
    }
    deeds
}

fn why_no_ai_was_seen(seen: &History, local_model_runtimes: &[&str]) -> Vec<EvidenceLine> {
    let mut lines = vec![EvidenceLine::stating(
        "No listed AI service was seen; it may use one that is not listed or a model on this computer, or have \
         nothing to do with AI",
    )];
    if seen.bare_address_connections > 0 {
        let line =
            EvidenceLine::stating("Made connections to bare addresses, which have no name to check against the list");
        lines.push(line.counted(seen.bare_address_connections));
    }
    if !local_model_runtimes.is_empty() {
        let line = EvidenceLine::stating("A program that runs AI models on this computer was open");
        lines.push(line.measured(local_model_runtimes.join(", ")));
    }
    lines
}

fn where_it_comes_from(origin: &Provenance, read: Read) -> Vec<EvidenceLine> {
    let mut lines: Vec<EvidenceLine> = Vec::new();
    match origin.signature {
        Signature::Unsigned => lines.push(EvidenceLine::stating("Not signed by any developer")),
        Signature::SelfSigned => lines.push(EvidenceLine::stating(
            "Signed without a developer identity, as a program built on this computer would be",
        )),
        Signature::Developer | Signature::Unknown => {}
    }
    if origin.is_in_unusual_place && !origin.location.is_empty() {
        let line = EvidenceLine::stating("Ran from outside the usual app folders");
        lines.push(match read {
            Read::WhileTheSessionRuns => line.measured(origin.location.clone()),
            Read::AfterTheSessionEnded => line,
        });
    }
    if origin.has_name_twin {
        lines.push(EvidenceLine::stating("Another app with the same name ran from a different place"));
    }
    lines
}

fn service_names(seen: &History, of_kind: fn(ServiceKind) -> bool) -> String {
    let names: Vec<&str> =
        seen.ai_services.iter().filter(|service| of_kind(service.kind)).map(|service| service.name).collect();
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::super::sample::Sample;
    use super::super::standing::Standing;
    use super::*;
    use crate::evidence::Assessment;

    #[derive(Default)]
    struct Recorder {
        history: History,
        seconds_recorded: u64,
    }

    impl Recorder {
        fn named(name: &str) -> Recorder {
            Recorder { history: History::of(name), seconds_recorded: 0 }
        }

        fn then(self, seconds: u32, sample: &Sample) -> Recorder {
            self.then_reacting(seconds, sample, false)
        }

        fn then_reacting(mut self, seconds: u32, sample: &Sample, reacts_to_input: bool) -> Recorder {
            for _ in 0..seconds {
                self.seconds_recorded += 1;
                self.history.push(sample.clone(), self.seconds_recorded);
                self.history.settle(
                    Standing {
                        assessment: Assessment::Idle,
                        reason: String::new(),
                        flags: Vec::new(),
                        leaves: Vec::new(),
                        is_user_facing: false,
                    },
                    reacts_to_input,
                );
            }
            self
        }

        fn contacting(mut self, host: &str) -> Recorder {
            self.history.remember_destinations(&[host.to_string()]);
            self.then(1, &Sample { connections: 1, ai_connections: 1, ..Sample::default() })
        }
    }

    fn hiding() -> Sample {
        Sample { hidden_on_screen_windows: 1, ..Sample::default() }
    }

    fn shown() -> Sample {
        Sample { shown_windows: 1, usable_windows: 1, ..Sample::default() }
    }

    fn listening() -> Sample {
        Sample { recording: true, ..Sample::default() }
    }

    fn quiet() -> Sample {
        Sample::default()
    }

    fn unsigned() -> Provenance {
        Provenance { signature: Signature::Unsigned, ..Provenance::default() }
    }

    fn judged_with(recorder: &Recorder, origin: &Provenance, relatives: &[Relative]) -> Option<AiFinding> {
        let subject = Subject { seen: &recorder.history, origin, relatives };
        judge(
            &subject,
            &Session {
                seconds_observed: recorder.seconds_recorded,
                local_model_runtimes: &[],
                read: Read::WhileTheSessionRuns,
            },
        )
    }

    fn judged(recorder: &Recorder) -> Option<AiFinding> {
        judged_with(recorder, &Provenance::default(), &[])
    }

    fn level(recorder: &Recorder) -> Option<Level> {
        judged(recorder).map(|finding| finding.level)
    }

    fn fact(seen: &str) -> EvidenceLine {
        EvidenceLine::stating(seen)
    }

    #[test]
    fn an_app_that_shows_itself_and_contacts_ai_uses_ai_in_the_open() {
        let app = Recorder::default().then(5, &shown()).contacting("chatgpt.com");
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, Level::AiUse);
        assert_eq!(finding.label, "Uses AI services");
        assert_eq!(
            finding.evidence,
            [
                fact("Contacted listed AI services").measured("OpenAI"),
                fact("Opened connections to listed AI services").measured("1 in the last minute"),
            ]
        );
    }

    #[test]
    fn an_app_with_nothing_to_explain_gets_no_finding() {
        assert_eq!(level(&Recorder::default().then(60, &shown())), None);
        assert_eq!(level(&Recorder::default().then(60, &hiding())), None, "hiding alone");
        assert_eq!(level(&Recorder::default().then(60, &listening())), None, "listening alone");
    }

    #[test]
    fn ai_with_windows_hidden_on_screen_for_long_enough_is_a_hidden_assistant() {
        let app = Recorder::default().contacting("api.openai.com").then(HIDING_HOLD_SECONDS, &hiding());
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, Level::HiddenAssistant);
        assert_eq!(finding.label, "Likely hidden AI assistant");
        assert!(finding.evidence.contains(&fact("Had windows that screen capture cannot see").measured("10s")));
    }

    #[test]
    fn hiding_for_less_than_the_hold_does_not_make_ai_use_serious() {
        let app =
            Recorder::default().then(5, &shown()).contacting("api.openai.com").then(HIDING_HOLD_SECONDS - 1, &hiding());
        assert_eq!(level(&app), Some(Level::AiUse));
    }

    #[test]
    fn hiding_long_before_or_after_the_ai_use_does_not_make_it_serious() {
        let hid_long_ago = Recorder::default().then(30, &hiding()).then(301, &shown()).contacting("api.openai.com");
        assert_eq!(level(&hid_long_ago), Some(Level::AiUse));
        let hid_long_after =
            Recorder::default().then(5, &shown()).contacting("api.openai.com").then(301, &shown()).then(30, &hiding());
        assert_eq!(level(&hid_long_after), Some(Level::AiUse));
    }

    #[test]
    fn a_named_assistant_that_hides_needs_no_listed_connection() {
        let assistant = Recorder::named("Cluely").then(HIDING_HOLD_SECONDS, &hiding());
        assert_eq!(level(&assistant), Some(Level::HiddenAssistant));
        let runtime = Recorder::named("ollama").then(HIDING_HOLD_SECONDS, &hiding());
        assert_eq!(level(&runtime), Some(Level::HiddenAssistant));
    }

    #[test]
    fn a_named_assistant_in_plain_view_is_reported_as_ai_use_with_its_name_as_the_evidence() {
        let finding = judged(&Recorder::named("Cluely").then(5, &shown())).unwrap();
        assert_eq!(finding.level, Level::AiUse);
        assert_eq!(finding.evidence, [fact("Carried the name of a known interview assistant")]);
        let finding = judged(&Recorder::named("ollama").then(5, &quiet())).unwrap();
        assert_eq!(finding.level, Level::AiUse);
        assert!(finding.evidence[0]
            .seen
            .starts_with("Carried the name of a program that runs AI models on this computer"));
        assert_eq!(finding.evidence[0].measure, None);
    }

    #[test]
    fn the_verdict_outlives_the_activity_and_says_how_long_ago_it_was() {
        let app = Recorder::default().contacting("api.openai.com").then(20, &hiding()).then(3900, &quiet());
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, Level::HiddenAssistant);
        assert_eq!(
            finding.evidence,
            [
                fact("Contacted listed AI services").measured("OpenAI"),
                fact("Had windows that screen capture cannot see").measured("20s"),
                fact("Windows that screen capture cannot see were last on screen").measured("1h 05m ago"),
                fact("Had no window of its own on screen that screen capture can see"),
            ]
        );
    }

    #[test]
    fn hidden_windows_seen_within_the_last_minute_are_not_described_as_past() {
        let hid_then_went_quiet_for =
            |seconds| Recorder::default().contacting("api.openai.com").then(20, &hiding()).then(seconds, &quiet());
        let says_when =
            |app: &Recorder| judged(app).unwrap().evidence.iter().any(|line| line.seen.contains("were last on screen"));
        assert!(!says_when(&hid_then_went_quiet_for(60)));
        assert!(says_when(&hid_then_went_quiet_for(61)));
    }

    #[test]
    fn ai_with_hidden_windows_that_stayed_off_screen_is_worth_a_closer_look() {
        let kept = Sample { hidden_off_screen_windows: 1, shown_windows: 1, ..Sample::default() };
        let app = Recorder::default().contacting("claude.ai").then(HIDING_HOLD_SECONDS, &kept);
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, Level::Suspected);
        assert_eq!(finding.label, "Worth a closer look");
        assert!(finding
            .evidence
            .contains(&fact("Had windows that screen capture cannot see which were not on screen").measured("10s")));
        let briefly = Recorder::default().contacting("claude.ai").then(HIDING_HOLD_SECONDS - 1, &kept);
        assert_eq!(level(&briefly), Some(Level::AiUse));
    }

    #[test]
    fn a_standalone_program_that_never_shows_a_window_listens_and_contacts_ai_is_worth_a_closer_look() {
        let app = Recorder::default().contacting("api.deepgram.com").then(LISTENING_HOLD_SECONDS, &listening());
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, Level::Suspected);
        assert_eq!(
            finding.evidence,
            [
                fact("Contacted listed AI services").measured("Deepgram"),
                fact("Opened connections to listed AI services").measured("1 in the last minute"),
                fact("Had no window of its own on screen that screen capture can see"),
                fact("Used the microphone, and contacted a speech-to-text service").measured("10s"),
                fact("Contacted listed speech-to-text services").measured("Deepgram"),
            ]
        );
    }

    #[test]
    fn the_same_program_is_plain_ai_use_when_it_shows_a_window_was_started_by_an_app_or_does_not_follow() {
        let shows = Recorder::default()
            .then(1, &shown())
            .contacting("api.deepgram.com")
            .then(LISTENING_HOLD_SECONDS, &listening());
        assert_eq!(level(&shows), Some(Level::AiUse));

        let hidden_helper =
            Recorder::default().contacting("api.deepgram.com").then(LISTENING_HOLD_SECONDS, &listening());
        let started = Provenance { launcher: Some("Terminal".into()), ..Provenance::default() };
        let finding = judged_with(&hidden_helper, &started, &[]).unwrap();
        assert_eq!(finding.level, Level::AiUse);
        assert_eq!(finding.evidence.last().unwrap(), &fact("Was started by Terminal"));

        let silent = Recorder::default().contacting("api.deepgram.com").then(LISTENING_HOLD_SECONDS - 1, &listening());
        assert_eq!(level(&silent), Some(Level::AiUse));
    }

    #[test]
    fn reacting_counts_as_following_only_after_the_hold() {
        let reacting =
            |seconds| Recorder::default().contacting("api.openai.com").then_reacting(seconds, &quiet(), true);
        assert_eq!(level(&reacting(REACTION_HOLD_SECONDS - 1)), Some(Level::AiUse));
        let finding = judged(&reacting(REACTION_HOLD_SECONDS)).unwrap();
        assert_eq!(finding.level, Level::Suspected);
        assert_eq!(
            finding.evidence.last().unwrap(),
            &fact("Its activity rose just after typing or clicking in other apps").measured("30s")
        );
    }

    #[test]
    fn hiding_while_listening_is_only_reported_for_an_app_of_unusual_origin() {
        let app =
            Recorder::default().then(HIDING_WHILE_FOLLOWING_HOLD_SECONDS, &Sample { recording: true, ..hiding() });
        assert_eq!(level(&app), None, "a call app with a hidden toolbar looks exactly like this");
        assert_eq!(
            judged_with(&app, &Provenance { signature: Signature::Developer, ..Provenance::default() }, &[])
                .map(|f| f.level),
            None
        );
        let finding = judged_with(&app, &unsigned(), &[]).unwrap();
        assert_eq!(finding.level, Level::Suspected);
        assert_eq!(
            finding.evidence,
            [
                fact("Had windows that screen capture cannot see").measured("30s"),
                fact("Used the microphone").measured("30s"),
                fact(
                    "No listed AI service was seen; it may use one that is not listed or a model on this computer, \
                     or have nothing to do with AI"
                ),
                fact("Not signed by any developer"),
            ]
        );
    }

    #[test]
    fn hiding_and_listening_at_different_times_do_not_go_together() {
        let app = Recorder::default().then(40, &hiding()).then(40, &listening());
        assert_eq!(judged_with(&app, &unsigned(), &[]).map(|finding| finding.level), None);
        let briefly =
            Recorder::default().then(HIDING_WHILE_FOLLOWING_HOLD_SECONDS - 1, &Sample { recording: true, ..hiding() });
        assert_eq!(judged_with(&briefly, &unsigned(), &[]).map(|finding| finding.level), None);
    }

    #[test]
    fn hiding_while_reacting_counts_like_hiding_while_listening() {
        let app = Recorder::default().then_reacting(HIDING_WHILE_FOLLOWING_HOLD_SECONDS, &hiding(), true);
        assert_eq!(judged_with(&app, &unsigned(), &[]).map(|finding| finding.level), Some(Level::Suspected));
    }

    #[test]
    fn bare_addresses_and_local_model_programs_are_mentioned_when_no_ai_was_seen() {
        let sample = Sample { recording: true, bare_address_connections: 2, ..hiding() };
        let app = Recorder::default().then(HIDING_WHILE_FOLLOWING_HOLD_SECONDS, &sample);
        let subject = Subject { seen: &app.history, origin: &unsigned(), relatives: &[] };
        let finding = judge(
            &subject,
            &Session {
                seconds_observed: app.seconds_recorded,
                local_model_runtimes: &["LM Studio", "ollama"],
                read: Read::WhileTheSessionRuns,
            },
        )
        .unwrap();
        let bare_addresses = fact("Made connections to bare addresses, which have no name to check against the list");
        assert!(finding.evidence.contains(&bare_addresses.clone().measured("60")));
        assert!(finding
            .evidence
            .contains(&fact("A program that runs AI models on this computer was open").measured("LM Studio, ollama")));

        let one = Recorder::default()
            .then(1, &Sample { bare_address_connections: 1, ..Sample::default() })
            .then(HIDING_WHILE_FOLLOWING_HOLD_SECONDS, &Sample { recording: true, ..hiding() });
        let lines = judged_with(&one, &unsigned(), &[]).unwrap().evidence;
        assert!(lines.contains(&bare_addresses.measured("1")));
        assert!(!lines.iter().any(|line| line.seen.contains("was open")));
    }

    #[test]
    fn an_app_that_hides_and_a_relative_that_uses_ai_are_both_hidden_assistants() {
        let overlay = Recorder::default().then(HIDING_HOLD_SECONDS, &hiding());
        let engine = Recorder::default().contacting("api.openai.com");
        let engine_origin = Provenance { launcher: Some("Overlay".into()), ..Provenance::default() };

        let children = [Relative { name: "engine", tie: Tie::StartedByIt, seen: &engine.history }];
        let finding = judged_with(&overlay, &Provenance::default(), &children).unwrap();
        assert_eq!(finding.level, Level::HiddenAssistant);
        assert_eq!(
            finding.evidence.last().unwrap(),
            &fact("Started engine, which contacted listed AI services").measured("OpenAI")
        );

        let parent = [Relative { name: "Overlay", tie: Tie::StartedIt, seen: &overlay.history }];
        let finding = judged_with(&engine, &engine_origin, &parent).unwrap();
        assert_eq!(finding.level, Level::HiddenAssistant);
        assert_eq!(
            finding.evidence.last().unwrap(),
            &fact("Was started by Overlay, which had windows that screen capture cannot see").measured("10s")
        );
        assert!(!finding.evidence.contains(&fact("Was started by Overlay")), "said once, not twice");
    }

    #[test]
    fn a_relative_that_hid_only_briefly_changes_nothing() {
        let overlay = Recorder::default().then(HIDING_HOLD_SECONDS - 1, &hiding());
        let engine = Recorder::default().then(1, &shown()).contacting("api.openai.com");
        let starter = [Relative { name: "Overlay", tie: Tie::StartedIt, seen: &overlay.history }];
        let finding = judged_with(&engine, &Provenance::default(), &starter).unwrap();
        assert_eq!(finding.level, Level::AiUse);
        assert_eq!(finding.evidence.last().unwrap(), &fact("Was started by Overlay"));
    }

    #[test]
    fn an_app_that_hides_and_a_relative_that_listens_need_an_unusual_origin_to_be_reported() {
        let overlay = Recorder::default().then(HIDING_HOLD_SECONDS, &hiding());
        let ears = Recorder::default().then(LISTENING_HOLD_SECONDS, &listening());
        let started = [Relative { name: "ears", tie: Tie::StartedByIt, seen: &ears.history }];
        assert_eq!(judged_with(&overlay, &Provenance::default(), &started).map(|finding| finding.level), None);
        let finding = judged_with(&overlay, &unsigned(), &started).unwrap();
        assert_eq!(finding.level, Level::Suspected);
        assert!(finding.evidence.contains(&fact("Started ears, which used the microphone").measured("10s")));
    }

    #[test]
    fn a_relative_is_described_by_everything_it_did() {
        let mut relative = Recorder::named("ollama").then(HIDING_HOLD_SECONDS, &Sample { recording: true, ..hiding() });
        relative.history.remember_destinations(&["claude.ai".to_string()]);
        let lines = what_a_relative_did(&Relative { name: "ollama", tie: Tie::StartedByIt, seen: &relative.history });
        assert_eq!(
            lines,
            [
                fact("Started ollama, which carried the name of a program that runs AI models on this computer"),
                fact("Started ollama, which contacted listed AI services").measured("Anthropic"),
                fact("Started ollama, which had windows that screen capture cannot see").measured("10s"),
                fact("Started ollama, which used the microphone").measured("10s"),
            ]
        );
        let assistant = Recorder::named("Cluely");
        let lines = what_a_relative_did(&Relative { name: "Cluely", tie: Tie::StartedIt, seen: &assistant.history });
        assert_eq!(lines, [fact("Was started by Cluely, which carried the name of a known interview assistant")]);
    }

    #[test]
    fn an_unusual_origin_is_spelled_out_and_an_unknown_one_says_nothing() {
        let app = Recorder::default().contacting("api.openai.com").then(HIDING_HOLD_SECONDS, &hiding());
        let lines = |origin: Provenance| judged_with(&app, &origin, &[]).unwrap().evidence[4..].to_vec();
        assert_eq!(lines(Provenance::default()), []);
        assert_eq!(lines(Provenance { signature: Signature::Developer, ..Provenance::default() }), []);
        assert_eq!(lines(unsigned()), [fact("Not signed by any developer")]);
        assert_eq!(
            lines(Provenance { signature: Signature::SelfSigned, ..Provenance::default() }),
            [fact("Signed without a developer identity, as a program built on this computer would be")]
        );
        assert_eq!(
            lines(Provenance {
                is_in_unusual_place: true,
                location: "~/Downloads/App.app".into(),
                has_name_twin: true,
                ..Provenance::default()
            }),
            [
                fact("Ran from outside the usual app folders").measured("~/Downloads/App.app"),
                fact("Another app with the same name ran from a different place"),
            ]
        );
        assert_eq!(lines(Provenance { is_in_unusual_place: true, ..Provenance::default() }), [], "no place to name");
    }

    #[test]
    fn where_an_app_comes_from_is_not_held_against_plain_ai_use() {
        let app = Recorder::default().then(5, &shown()).contacting("chatgpt.com");
        let evidence = judged_with(&app, &unsigned(), &[]).unwrap().evidence;
        assert!(!evidence.iter().any(|line| line.seen.contains("igned")), "{evidence:?}");
    }

    #[test]
    fn several_services_are_listed_and_old_connections_are_not_called_recent() {
        let app = Recorder::default()
            .then(1, &shown())
            .contacting("api.openai.com")
            .contacting("api.anthropic.com")
            .then(60, &shown());
        assert_eq!(
            judged(&app).unwrap().evidence,
            [fact("Contacted listed AI services").measured("OpenAI, Anthropic")]
        );
        let busy = Recorder::default().then(1, &shown()).contacting("api.openai.com").contacting("api.openai.com");
        assert_eq!(
            judged(&busy).unwrap().evidence[1],
            fact("Opened connections to listed AI services").measured("2 in the last minute")
        );
    }
}
