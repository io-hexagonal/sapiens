// SPDX-License-Identifier: AGPL-3.0-only
use crate::duration_in_words::duration_in_words;
use crate::evidence::{AiFinding, AiFindingLevel};
use crate::evidence_line::EvidenceLine;
use crate::listed::ai_tools::ServiceKind;
use crate::origin::{Origin, Signature};

use super::family::{Relative, Tie};
use super::history::History;

const FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS: u32 = 10;
const FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS: u32 = 10;
const FEWEST_SECONDS_REACTING_BEFORE_IT_COUNTS: u32 = 30;
const FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS: u32 = 30;
const LONGEST_SECONDS_SINCE_IT_HID_LEFT_UNSAID: u64 = 60;
const FEWEST_SECONDS_AN_AI_TOOL_IS_IN_USE_BEFORE_IT_COUNTS: u32 = 10;

const CARRIED_THE_NAME_OF_AN_ASSISTANT: &str = "carried the name of a known interview assistant";
const CARRIED_THE_NAME_OF_AN_AI_TOOL: &str = "carried the name of a listed AI tool";
const CONTACTED_AI_SERVICES: &str = "contacted listed AI services";
const HAD_WINDOWS_HIDDEN_FROM_CAPTURE: &str = "had windows that screen capture cannot see";

pub(super) struct Subject<'a> {
    pub history: &'a History,
    pub origin: &'a Origin,
    pub relatives: &'a [Relative<'a>],
}

pub(super) struct Surroundings<'a> {
    pub seconds_since_the_rules_began: u64,
    pub local_model_runtimes: &'a [&'a str],
    pub moment: Moment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Moment {
    WhileTheSessionRuns,
    AfterTheSessionEnded,
}

struct Traits {
    uses_ai: bool,
    hides_from_capture_on_screen: bool,
    hides_around_ai: bool,
    keeps_hidden_windows_off_screen: bool,
    was_never_seen: bool,
    listens: bool,
    reacts: bool,
    hides_while_following: bool,
}

impl Traits {
    fn of(history: &History) -> Traits {
        let is_named_as_an_ai_tool = history.service_of_the_ai_tool_it_is_named_as.is_some();
        let is_an_ai_tool_that_was_not_idle = is_named_as_an_ai_tool
            && history.seconds_not_idle() >= FEWEST_SECONDS_AN_AI_TOOL_IS_IN_USE_BEFORE_IT_COUNTS;
        let is_ai_by_name = history.is_named_assistant || history.is_named_local_runtime;
        let hides_from_capture_on_screen =
            history.seconds_hidden_from_capture_on_screen >= FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS;
        Traits {
            uses_ai: is_ai_by_name || is_an_ai_tool_that_was_not_idle || !history.ai_services.is_empty(),
            hides_from_capture_on_screen,
            hides_around_ai: hides_from_capture_on_screen
                && (is_ai_by_name || is_named_as_an_ai_tool || history.has_hidden_around_ai_contact),
            keeps_hidden_windows_off_screen: history.seconds_hidden_from_capture_off_screen
                >= FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS,
            was_never_seen: history.shown_seconds == 0 && history.unseen_ai_seconds > 0,
            listens: history.microphone_seconds >= FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS,
            reacts: history.reacting_seconds >= FEWEST_SECONDS_REACTING_BEFORE_IT_COUNTS,
            hides_while_following: history.hidden_while_following_seconds
                >= FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS,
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

fn level_of_finding(subject: &Subject) -> Option<(AiFindingLevel, Option<ReasonForACloserLook>)> {
    let own = Traits::of(subject.history);
    let family: Vec<Traits> = subject.relatives.iter().map(|relative| Traits::of(relative.history)).collect();
    let a_relative = |test: fn(&Traits) -> bool| family.iter().any(test);

    let is_hidden_assistant = own.hides_around_ai
        || (own.hides_from_capture_on_screen && a_relative(|relative| relative.uses_ai))
        || (own.uses_ai && a_relative(|relative| relative.hides_from_capture_on_screen));
    if is_hidden_assistant {
        return Some((AiFindingLevel::HiddenAssistant, None));
    }
    if own.uses_ai {
        let stands_alone = subject.origin.launcher.is_none() && subject.relatives.is_empty();
        return Some(if own.keeps_hidden_windows_off_screen {
            (AiFindingLevel::Suspected, Some(ReasonForACloserLook::AiWithHiddenWindowsOffScreen))
        } else if stands_alone && own.was_never_seen && own.follows() {
            (AiFindingLevel::Suspected, Some(ReasonForACloserLook::AiFromAProgramNeverSeen))
        } else {
            (AiFindingLevel::AiUse, None)
        });
    }
    let hides_and_follows =
        own.hides_while_following || (own.hides_from_capture_on_screen && a_relative(Traits::follows));
    (hides_and_follows && subject.origin.is_out_of_the_ordinary())
        .then_some((AiFindingLevel::Suspected, Some(ReasonForACloserLook::HidingAndFollowingWithNoAiSeen)))
}

pub(super) fn judge(subject: &Subject, surroundings: &Surroundings) -> Option<AiFinding> {
    let (level, reason_for_a_closer_look) = level_of_finding(subject)?;
    let mut evidence = what_was_seen(subject.history, surroundings);
    evidence.extend(subject.relatives.iter().flat_map(what_a_relative_did));
    if subject.relatives.iter().all(|relative| relative.tie != Tie::StartedIt) {
        let launcher = subject.origin.launcher.as_ref();
        evidence.extend(launcher.map(|launcher| EvidenceLine::stating(format!("Was started by {launcher}"))));
    }
    if reason_for_a_closer_look == Some(ReasonForACloserLook::HidingAndFollowingWithNoAiSeen) {
        evidence.extend(why_no_ai_was_seen(subject.history, surroundings.local_model_runtimes));
    }
    if level != AiFindingLevel::AiUse {
        evidence.extend(where_it_comes_from(subject.origin, surroundings.moment));
    }
    Some(AiFinding::new(level, evidence))
}

fn what_was_seen(history: &History, surroundings: &Surroundings) -> Vec<EvidenceLine> {
    let traits = Traits::of(history);
    let mut lines: Vec<EvidenceLine> = Vec::new();
    if history.is_named_assistant {
        lines.push(EvidenceLine::stating(as_a_sentence(CARRIED_THE_NAME_OF_AN_ASSISTANT)));
    }
    if history.is_named_local_runtime {
        lines.push(EvidenceLine::stating(
            "Carried the name of a program that runs AI models on this computer, where answers need no connection \
             to a listed service",
        ));
    }
    if let Some(service) = history.service_of_the_ai_tool_it_is_named_as {
        let line = EvidenceLine::stating(as_a_sentence(CARRIED_THE_NAME_OF_AN_AI_TOOL));
        lines.push(line.naming_services(vec![service.to_string()]));
    }
    if !history.ai_services.is_empty() {
        lines.push(
            EvidenceLine::stating(as_a_sentence(CONTACTED_AI_SERVICES))
                .naming_services(service_names(history, |_| true)),
        );
        lines.extend(how_many_connections_it_opened(history, surroundings.moment));
    }
    if history.seconds_hidden_from_capture_on_screen > 0 {
        let line = EvidenceLine::stating(as_a_sentence(HAD_WINDOWS_HIDDEN_FROM_CAPTURE));
        lines.push(line.lasting(history.seconds_hidden_from_capture_on_screen));
        lines.extend(when_it_last_hid_on_screen(history, surroundings));
    }
    if history.seconds_hidden_from_capture_off_screen > 0 {
        let line = EvidenceLine::stating("Had windows that screen capture cannot see which were not on screen");
        lines.push(line.lasting(history.seconds_hidden_from_capture_off_screen));
    }
    if traits.was_never_seen {
        lines.push(EvidenceLine::stating("Had no window of its own on screen that screen capture can see"));
    }
    if history.microphone_seconds > 0 {
        lines.extend(how_it_listened(history));
    }
    if traits.reacts {
        let line = EvidenceLine::stating("Its activity rose just after typing or clicking in other apps");
        lines.push(line.lasting(history.reacting_seconds));
    }
    lines
}

fn how_many_connections_it_opened(history: &History, moment: Moment) -> Option<EvidenceLine> {
    let line = EvidenceLine::stating("Opened connections to listed AI services");
    match moment {
        Moment::WhileTheSessionRuns => {
            let in_the_last_minute =
                history.the_last_minute().iter().map(|sample| sample.ai_connections).fold(0, u32::saturating_add);
            (in_the_last_minute > 0).then(|| line.measured(format!("{in_the_last_minute} in the last minute")))
        }
        Moment::AfterTheSessionEnded => (history.ai_connections > 0).then(|| line.counted(history.ai_connections)),
    }
}

fn when_it_last_hid_on_screen(history: &History, surroundings: &Surroundings) -> Option<EvidenceLine> {
    let seconds_since =
        history.last_hidden_at_second.map_or(0, |at| surroundings.seconds_since_the_rules_began.saturating_sub(at));
    if seconds_since <= LONGEST_SECONDS_SINCE_IT_HID_LEFT_UNSAID {
        return None;
    }
    let how_long = duration_in_words(u32::try_from(seconds_since).unwrap_or(u32::MAX));
    let counted_back_from = match surroundings.moment {
        Moment::WhileTheSessionRuns => "ago",
        Moment::AfterTheSessionEnded => "before the end",
    };
    let line = EvidenceLine::stating("Windows that screen capture cannot see were last on screen");
    Some(line.measured(format!("{how_long} {counted_back_from}")))
}

fn how_it_listened(history: &History) -> Vec<EvidenceLine> {
    let speech_services = service_names(history, |kind| kind == ServiceKind::SpeechToText);
    if speech_services.is_empty() {
        return vec![EvidenceLine::stating("Used the microphone").lasting(history.microphone_seconds)];
    }
    vec![
        EvidenceLine::stating("Used the microphone, and contacted a speech-to-text service")
            .lasting(history.microphone_seconds),
        EvidenceLine::stating("Contacted listed speech-to-text services").naming_services(speech_services),
    ]
}

fn what_a_relative_did(relative: &Relative) -> Vec<EvidenceLine> {
    let tie = match relative.tie {
        Tie::StartedIt => format!("Was started by {}", relative.name),
        Tie::StartedByIt => format!("Started {}", relative.name),
    };
    let deeds = what_bears_on_ai_in(relative.history);
    if deeds.is_empty() {
        return vec![EvidenceLine::stating(tie)];
    }
    deeds.into_iter().map(|deed| EvidenceLine { seen: format!("{tie}, which {}", deed.seen), ..deed }).collect()
}

fn what_bears_on_ai_in(history: &History) -> Vec<EvidenceLine> {
    let traits = Traits::of(history);
    let mut deeds: Vec<EvidenceLine> = Vec::new();
    if history.is_named_assistant {
        deeds.push(EvidenceLine::stating(CARRIED_THE_NAME_OF_AN_ASSISTANT));
    }
    if history.is_named_local_runtime {
        deeds.push(EvidenceLine::stating("carried the name of a program that runs AI models on this computer"));
    }
    if let Some(service) = history.service_of_the_ai_tool_it_is_named_as {
        deeds.push(EvidenceLine::stating(CARRIED_THE_NAME_OF_AN_AI_TOOL).naming_services(vec![service.to_string()]));
    }
    if !history.ai_services.is_empty() {
        deeds.push(EvidenceLine::stating(CONTACTED_AI_SERVICES).naming_services(service_names(history, |_| true)));
    }
    if traits.hides_from_capture_on_screen {
        let deed = EvidenceLine::stating(HAD_WINDOWS_HIDDEN_FROM_CAPTURE);
        deeds.push(deed.lasting(history.seconds_hidden_from_capture_on_screen));
    }
    if traits.listens {
        deeds.push(EvidenceLine::stating("used the microphone").lasting(history.microphone_seconds));
    }
    deeds
}

fn why_no_ai_was_seen(history: &History, local_model_runtimes: &[&str]) -> Vec<EvidenceLine> {
    let mut lines = vec![EvidenceLine::stating(
        "No listed AI service was seen; it may use one that is not listed or a model on this computer, or have \
         nothing to do with AI",
    )];
    if history.bare_address_connections > 0 {
        let line =
            EvidenceLine::stating("Made connections to bare addresses, which have no name to check against the list");
        lines.push(line.counted(history.bare_address_connections));
    }
    if !local_model_runtimes.is_empty() {
        let line = EvidenceLine::stating("A program that runs AI models on this computer was open");
        lines.push(line.measured(local_model_runtimes.join(", ")));
    }
    lines
}

fn where_it_comes_from(origin: &Origin, moment: Moment) -> Vec<EvidenceLine> {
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
        lines.push(match moment {
            Moment::WhileTheSessionRuns => line.measured(origin.location.clone()),
            Moment::AfterTheSessionEnded => line,
        });
    }
    if origin.has_name_twin {
        lines.push(EvidenceLine::stating("Another app with the same name ran from a different place"));
    }
    lines
}

fn as_a_sentence(phrase: &str) -> String {
    let mut letters = phrase.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn service_names(history: &History, of_kind: fn(ServiceKind) -> bool) -> Vec<String> {
    history.ai_services.iter().filter(|service| of_kind(service.kind)).map(|service| service.name.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::super::examples::{hiding, idle};
    use super::super::sample::Sample;
    use super::*;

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
                self.history.settle(idle(), reacts_to_input);
            }
            self
        }

        fn contacting(mut self, destination: &str) -> Recorder {
            self.history.remember_destinations(&[destination.to_string()]);
            self.then(1, &Sample { connections: 1, ai_connections: 1, ..Sample::default() })
        }
    }

    fn shown() -> Sample {
        Sample { shown_windows: 1, usable_windows: 1, ..Sample::default() }
    }

    fn listening() -> Sample {
        Sample { is_using_microphone: true, ..Sample::default() }
    }

    fn quiet() -> Sample {
        Sample::default()
    }

    fn unsigned() -> Origin {
        Origin { signature: Signature::Unsigned, ..Origin::default() }
    }

    fn judged_with(recorder: &Recorder, origin: &Origin, relatives: &[Relative]) -> Option<AiFinding> {
        let subject = Subject { history: &recorder.history, origin, relatives };
        judge(
            &subject,
            &Surroundings {
                seconds_since_the_rules_began: recorder.seconds_recorded,
                local_model_runtimes: &[],
                moment: Moment::WhileTheSessionRuns,
            },
        )
    }

    fn judged(recorder: &Recorder) -> Option<AiFinding> {
        judged_with(recorder, &Origin::default(), &[])
    }

    fn level(recorder: &Recorder) -> Option<AiFindingLevel> {
        judged(recorder).map(|finding| finding.level)
    }

    fn fact(history: &str) -> EvidenceLine {
        EvidenceLine::stating(history)
    }

    fn names(services: &[&str]) -> Vec<String> {
        services.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn an_app_that_shows_itself_and_contacts_ai_uses_ai_in_the_open() {
        let app = Recorder::default().then(5, &shown()).contacting("chatgpt.com");
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, AiFindingLevel::AiUse);
        assert_eq!(finding.label, "Uses AI services");
        assert_eq!(
            finding.evidence,
            [
                fact("Contacted listed AI services").naming_services(names(&["OpenAI"])),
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
    fn ai_with_windows_hidden_from_capture_on_screen_for_long_enough_is_a_hidden_assistant() {
        let app =
            Recorder::default().contacting("api.openai.com").then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &hiding());
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, AiFindingLevel::HiddenAssistant);
        assert_eq!(finding.label, "Likely hidden AI assistant");
        assert!(finding.evidence.contains(&fact("Had windows that screen capture cannot see").measured("10s")));
    }

    #[test]
    fn hiding_for_less_than_the_hold_does_not_make_ai_use_serious() {
        let app = Recorder::default()
            .then(5, &shown())
            .contacting("api.openai.com")
            .then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS - 1, &hiding());
        assert_eq!(level(&app), Some(AiFindingLevel::AiUse));
    }

    #[test]
    fn hiding_long_before_or_after_the_ai_use_does_not_make_it_serious() {
        let hid_long_ago = Recorder::default().then(30, &hiding()).then(301, &shown()).contacting("api.openai.com");
        assert_eq!(level(&hid_long_ago), Some(AiFindingLevel::AiUse));
        let hid_long_after =
            Recorder::default().then(5, &shown()).contacting("api.openai.com").then(301, &shown()).then(30, &hiding());
        assert_eq!(level(&hid_long_after), Some(AiFindingLevel::AiUse));
    }

    #[test]
    fn a_named_assistant_that_hides_needs_no_listed_connection() {
        let assistant = Recorder::named("Cluely").then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &hiding());
        assert_eq!(level(&assistant), Some(AiFindingLevel::HiddenAssistant));
        let runtime = Recorder::named("ollama").then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &hiding());
        assert_eq!(level(&runtime), Some(AiFindingLevel::HiddenAssistant));
    }

    #[test]
    fn a_named_assistant_in_plain_view_is_reported_as_ai_use_with_its_name_as_the_evidence() {
        let finding = judged(&Recorder::named("Cluely").then(5, &shown())).unwrap();
        assert_eq!(finding.level, AiFindingLevel::AiUse);
        assert_eq!(finding.evidence, [fact("Carried the name of a known interview assistant")]);
        let finding = judged(&Recorder::named("ollama").then(5, &quiet())).unwrap();
        assert_eq!(finding.level, AiFindingLevel::AiUse);
        assert!(finding.evidence[0]
            .seen
            .starts_with("Carried the name of a program that runs AI models on this computer"));
        assert_eq!(finding.evidence[0].measure, None);
    }

    #[test]
    fn the_finding_outlives_the_activity_and_says_how_long_ago_it_was() {
        let app = Recorder::default().contacting("api.openai.com").then(20, &hiding()).then(3900, &quiet());
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, AiFindingLevel::HiddenAssistant);
        assert_eq!(
            finding.evidence,
            [
                fact("Contacted listed AI services").naming_services(names(&["OpenAI"])),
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
        let kept = Sample { off_screen_windows_hidden_from_capture: 1, shown_windows: 1, ..Sample::default() };
        let app = Recorder::default().contacting("claude.ai").then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &kept);
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, AiFindingLevel::Suspected);
        assert_eq!(finding.label, "Worth a closer look");
        assert!(finding
            .evidence
            .contains(&fact("Had windows that screen capture cannot see which were not on screen").measured("10s")));
        let briefly =
            Recorder::default().contacting("claude.ai").then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS - 1, &kept);
        assert_eq!(level(&briefly), Some(AiFindingLevel::AiUse));
    }

    #[test]
    fn a_standalone_program_that_never_shows_a_window_listens_and_contacts_ai_is_worth_a_closer_look() {
        let app = Recorder::default()
            .contacting("api.deepgram.com")
            .then(FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS, &listening());
        let finding = judged(&app).unwrap();
        assert_eq!(finding.level, AiFindingLevel::Suspected);
        assert_eq!(
            finding.evidence,
            [
                fact("Contacted listed AI services").naming_services(names(&["Deepgram"])),
                fact("Opened connections to listed AI services").measured("1 in the last minute"),
                fact("Had no window of its own on screen that screen capture can see"),
                fact("Used the microphone, and contacted a speech-to-text service").measured("10s"),
                fact("Contacted listed speech-to-text services").naming_services(names(&["Deepgram"])),
            ]
        );
    }

    #[test]
    fn the_same_program_is_plain_ai_use_when_it_shows_a_window_was_started_by_an_app_or_does_not_follow() {
        let shows = Recorder::default()
            .then(1, &shown())
            .contacting("api.deepgram.com")
            .then(FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS, &listening());
        assert_eq!(level(&shows), Some(AiFindingLevel::AiUse));

        let hidden_helper = Recorder::default()
            .contacting("api.deepgram.com")
            .then(FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS, &listening());
        let started = Origin { launcher: Some("Terminal".into()), ..Origin::default() };
        let finding = judged_with(&hidden_helper, &started, &[]).unwrap();
        assert_eq!(finding.level, AiFindingLevel::AiUse);
        assert_eq!(finding.evidence.last().unwrap(), &fact("Was started by Terminal"));

        let silent = Recorder::default()
            .contacting("api.deepgram.com")
            .then(FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS - 1, &listening());
        assert_eq!(level(&silent), Some(AiFindingLevel::AiUse));
    }

    #[test]
    fn reacting_counts_as_following_only_after_the_hold() {
        let reacting =
            |seconds| Recorder::default().contacting("api.openai.com").then_reacting(seconds, &quiet(), true);
        assert_eq!(level(&reacting(FEWEST_SECONDS_REACTING_BEFORE_IT_COUNTS - 1)), Some(AiFindingLevel::AiUse));
        let finding = judged(&reacting(FEWEST_SECONDS_REACTING_BEFORE_IT_COUNTS)).unwrap();
        assert_eq!(finding.level, AiFindingLevel::Suspected);
        assert_eq!(
            finding.evidence.last().unwrap(),
            &fact("Its activity rose just after typing or clicking in other apps").measured("30s")
        );
    }

    #[test]
    fn hiding_while_listening_is_only_reported_for_an_app_of_unusual_origin() {
        let app = Recorder::default().then(
            FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS,
            &Sample { is_using_microphone: true, ..hiding() },
        );
        assert_eq!(level(&app), None, "a call app with a hidden toolbar looks exactly like this");
        assert_eq!(
            judged_with(&app, &Origin { signature: Signature::Developer, ..Origin::default() }, &[]).map(|f| f.level),
            None
        );
        let finding = judged_with(&app, &unsigned(), &[]).unwrap();
        assert_eq!(finding.level, AiFindingLevel::Suspected);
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
        let briefly = Recorder::default().then(
            FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS - 1,
            &Sample { is_using_microphone: true, ..hiding() },
        );
        assert_eq!(judged_with(&briefly, &unsigned(), &[]).map(|finding| finding.level), None);
    }

    #[test]
    fn hiding_while_reacting_counts_like_hiding_while_listening() {
        let app =
            Recorder::default().then_reacting(FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS, &hiding(), true);
        assert_eq!(judged_with(&app, &unsigned(), &[]).map(|finding| finding.level), Some(AiFindingLevel::Suspected));
    }

    #[test]
    fn bare_addresses_and_local_model_programs_are_mentioned_when_no_ai_was_seen() {
        let sample = Sample { is_using_microphone: true, bare_address_connections: 2, ..hiding() };
        let app = Recorder::default().then(FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS, &sample);
        let subject = Subject { history: &app.history, origin: &unsigned(), relatives: &[] };
        let finding = judge(
            &subject,
            &Surroundings {
                seconds_since_the_rules_began: app.seconds_recorded,
                local_model_runtimes: &["LM Studio", "ollama"],
                moment: Moment::WhileTheSessionRuns,
            },
        )
        .unwrap();
        let bare_addresses = fact("Made connections to bare addresses, which have no name to check against the list");
        assert!(finding.evidence.contains(&bare_addresses.clone().measured("60")));
        assert!(finding
            .evidence
            .contains(&fact("A program that runs AI models on this computer was open").measured("LM Studio, ollama")));

        let one = Recorder::default().then(1, &Sample { bare_address_connections: 1, ..Sample::default() }).then(
            FEWEST_SECONDS_HIDING_WHILE_FOLLOWING_BEFORE_IT_COUNTS,
            &Sample { is_using_microphone: true, ..hiding() },
        );
        let lines = judged_with(&one, &unsigned(), &[]).unwrap().evidence;
        assert!(lines.contains(&bare_addresses.measured("1")));
        assert!(!lines.iter().any(|line| line.seen.contains("was open")));
    }

    #[test]
    fn an_app_that_hides_and_a_relative_that_uses_ai_are_both_hidden_assistants() {
        let overlay = Recorder::default().then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &hiding());
        let engine = Recorder::default().contacting("api.openai.com");
        let engine_origin = Origin { launcher: Some("Overlay".into()), ..Origin::default() };

        let children = [Relative { name: "engine", tie: Tie::StartedByIt, history: &engine.history }];
        let finding = judged_with(&overlay, &Origin::default(), &children).unwrap();
        assert_eq!(finding.level, AiFindingLevel::HiddenAssistant);
        assert_eq!(
            finding.evidence.last().unwrap(),
            &fact("Started engine, which contacted listed AI services").naming_services(names(&["OpenAI"]))
        );

        let parent = [Relative { name: "Overlay", tie: Tie::StartedIt, history: &overlay.history }];
        let finding = judged_with(&engine, &engine_origin, &parent).unwrap();
        assert_eq!(finding.level, AiFindingLevel::HiddenAssistant);
        assert_eq!(
            finding.evidence.last().unwrap(),
            &fact("Was started by Overlay, which had windows that screen capture cannot see").measured("10s")
        );
        assert!(!finding.evidence.contains(&fact("Was started by Overlay")), "said once, not twice");
    }

    #[test]
    fn a_relative_that_hid_only_briefly_changes_nothing() {
        let overlay = Recorder::default().then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS - 1, &hiding());
        let engine = Recorder::default().then(1, &shown()).contacting("api.openai.com");
        let starter = [Relative { name: "Overlay", tie: Tie::StartedIt, history: &overlay.history }];
        let finding = judged_with(&engine, &Origin::default(), &starter).unwrap();
        assert_eq!(finding.level, AiFindingLevel::AiUse);
        assert_eq!(finding.evidence.last().unwrap(), &fact("Was started by Overlay"));
    }

    #[test]
    fn an_app_that_hides_and_a_relative_that_listens_need_an_unusual_origin_to_be_reported() {
        let overlay = Recorder::default().then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &hiding());
        let ears = Recorder::default().then(FEWEST_SECONDS_LISTENING_BEFORE_IT_COUNTS, &listening());
        let started = [Relative { name: "ears", tie: Tie::StartedByIt, history: &ears.history }];
        assert_eq!(judged_with(&overlay, &Origin::default(), &started).map(|finding| finding.level), None);
        let finding = judged_with(&overlay, &unsigned(), &started).unwrap();
        assert_eq!(finding.level, AiFindingLevel::Suspected);
        assert!(finding.evidence.contains(&fact("Started ears, which used the microphone").measured("10s")));
    }

    #[test]
    fn a_relative_is_described_by_everything_it_did() {
        let mut relative = Recorder::named("ollama")
            .then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &Sample { is_using_microphone: true, ..hiding() });
        relative.history.remember_destinations(&["claude.ai".to_string()]);
        let lines =
            what_a_relative_did(&Relative { name: "ollama", tie: Tie::StartedByIt, history: &relative.history });
        assert_eq!(
            lines,
            [
                fact("Started ollama, which carried the name of a program that runs AI models on this computer"),
                fact("Started ollama, which contacted listed AI services").naming_services(names(&["Anthropic"])),
                fact("Started ollama, which had windows that screen capture cannot see").measured("10s"),
                fact("Started ollama, which used the microphone").measured("10s"),
            ]
        );
        let assistant = Recorder::named("Cluely");
        let lines = what_a_relative_did(&Relative { name: "Cluely", tie: Tie::StartedIt, history: &assistant.history });
        assert_eq!(lines, [fact("Was started by Cluely, which carried the name of a known interview assistant")]);
    }

    #[test]
    fn an_unusual_origin_is_spelled_out_and_an_unknown_one_says_nothing() {
        let app =
            Recorder::default().contacting("api.openai.com").then(FEWEST_SECONDS_HIDING_BEFORE_IT_COUNTS, &hiding());
        let lines = |origin: Origin| judged_with(&app, &origin, &[]).unwrap().evidence[4..].to_vec();
        assert_eq!(lines(Origin::default()), []);
        assert_eq!(lines(Origin { signature: Signature::Developer, ..Origin::default() }), []);
        assert_eq!(lines(unsigned()), [fact("Not signed by any developer")]);
        assert_eq!(
            lines(Origin { signature: Signature::SelfSigned, ..Origin::default() }),
            [fact("Signed without a developer identity, as a program built on this computer would be")]
        );
        assert_eq!(
            lines(Origin {
                is_in_unusual_place: true,
                location: "~/Downloads/App.app".into(),
                has_name_twin: true,
                ..Origin::default()
            }),
            [
                fact("Ran from outside the usual app folders").measured("~/Downloads/App.app"),
                fact("Another app with the same name ran from a different place"),
            ]
        );
        assert_eq!(lines(Origin { is_in_unusual_place: true, ..Origin::default() }), [], "no place to name");
    }

    #[test]
    fn where_an_app_comes_from_is_not_held_against_plain_ai_use() {
        let app = Recorder::default().then(5, &shown()).contacting("chatgpt.com");
        let evidence = judged_with(&app, &unsigned(), &[]).unwrap().evidence;
        assert!(!evidence.iter().any(|line| line.seen.contains("igned")), "{evidence:?}");
    }

    #[test]
    fn several_services_are_listed_and_old_connections_are_not_called_the_last_minute() {
        let app = Recorder::default()
            .then(1, &shown())
            .contacting("api.openai.com")
            .contacting("api.anthropic.com")
            .then(60, &shown());
        assert_eq!(
            judged(&app).unwrap().evidence,
            [fact("Contacted listed AI services").naming_services(names(&["OpenAI", "Anthropic"]))]
        );
        let busy = Recorder::default().then(1, &shown()).contacting("api.openai.com").contacting("api.openai.com");
        assert_eq!(
            judged(&busy).unwrap().evidence[1],
            fact("Opened connections to listed AI services").measured("2 in the last minute")
        );
    }
}
