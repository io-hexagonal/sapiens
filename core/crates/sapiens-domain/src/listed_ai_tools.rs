// SPDX-License-Identifier: AGPL-3.0-only
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ServiceKind {
    Model,
    CodingAssistant,
    SpeechToText,
    InterviewAssistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Service {
    pub name: &'static str,
    pub kind: ServiceKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Covers {
    ThisNameOnly,
    WholeDomain,
}

struct Listing {
    name: &'static str,
    covers: Covers,
    service: Service,
}

const fn this_name(name: &'static str, service: &'static str, kind: ServiceKind) -> Listing {
    Listing { name, covers: Covers::ThisNameOnly, service: Service { name: service, kind } }
}

const fn domain(name: &'static str, service: &'static str, kind: ServiceKind) -> Listing {
    Listing { name, covers: Covers::WholeDomain, service: Service { name: service, kind } }
}

use ServiceKind::{CodingAssistant, InterviewAssistant, Model, SpeechToText};

const LISTINGS: &[Listing] = &[
    this_name("api.openai.com", "OpenAI", Model),
    domain("chatgpt.com", "OpenAI", Model),
    this_name("chat.openai.com", "OpenAI", Model),
    domain("openai.azure.com", "Azure OpenAI", Model),
    this_name("api.anthropic.com", "Anthropic", Model),
    domain("claude.ai", "Anthropic", Model),
    this_name("generativelanguage.googleapis.com", "Google Gemini", Model),
    this_name("gemini.google.com", "Google Gemini", Model),
    this_name("aistudio.google.com", "Google Gemini", Model),
    this_name("copilot.microsoft.com", "Microsoft Copilot", Model),
    this_name("api.x.ai", "xAI", Model),
    domain("grok.com", "xAI", Model),
    this_name("api.mistral.ai", "Mistral", Model),
    this_name("chat.mistral.ai", "Mistral", Model),
    this_name("api.groq.com", "Groq", Model),
    this_name("api.perplexity.ai", "Perplexity", Model),
    this_name("www.perplexity.ai", "Perplexity", Model),
    this_name("perplexity.ai", "Perplexity", Model),
    this_name("api.deepseek.com", "DeepSeek", Model),
    this_name("chat.deepseek.com", "DeepSeek", Model),
    this_name("api.cohere.com", "Cohere", Model),
    this_name("api.cohere.ai", "Cohere", Model),
    this_name("openrouter.ai", "OpenRouter", Model),
    this_name("api.together.xyz", "Together", Model),
    this_name("api.together.ai", "Together", Model),
    this_name("api.fireworks.ai", "Fireworks", Model),
    this_name("api.cerebras.ai", "Cerebras", Model),
    this_name("api.replicate.com", "Replicate", Model),
    this_name("api-inference.huggingface.co", "Hugging Face", Model),
    domain("githubcopilot.com", "GitHub Copilot", CodingAssistant),
    domain("cursor.sh", "Cursor", CodingAssistant),
    this_name("server.codeium.com", "Codeium", CodingAssistant),
    this_name("api.deepgram.com", "Deepgram", SpeechToText),
    this_name("api.assemblyai.com", "AssemblyAI", SpeechToText),
    this_name("api.gladia.io", "Gladia", SpeechToText),
    this_name("api.rev.ai", "Rev AI", SpeechToText),
    domain("cluely.com", "Cluely", InterviewAssistant),
    domain("interviewcoder.co", "Interview Coder", InterviewAssistant),
    domain("finalroundai.com", "Final Round AI", InterviewAssistant),
];

const NORMALIZED_INTERVIEW_ASSISTANT_NAMES: &[&str] =
    &["cluely", "interviewcoder", "finalroundai", "lockedinai", "parakeetai"];

const NORMALIZED_LOCAL_MODEL_RUNTIME_NAMES: &[&str] =
    &["ollama", "lmstudio", "llamaserver", "llamacpp", "gpt4all", "koboldcpp"];

const NORMALIZED_NAMES_OF_AI_TOOLS_AND_THE_SERVICE_OF_EACH: &[(&str, &str)] = &[
    ("claude", "Anthropic"),
    ("claudecode", "Anthropic"),
    ("chatgpt", "OpenAI"),
    ("chatgptatlas", "OpenAI"),
    ("codex", "OpenAI"),
    ("gemini", "Google Gemini"),
    ("copilot", "Microsoft Copilot"),
    ("microsoftcopilot", "Microsoft Copilot"),
    ("perplexity", "Perplexity"),
    ("comet", "Perplexity"),
    ("grok", "xAI"),
    ("deepseek", "DeepSeek"),
    ("lechat", "Mistral"),
    ("cursor", "Cursor"),
    ("windsurf", "Codeium"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeviceProgramPurpose {
    ChangesAFaceOrAVoice,
    PassesACameraOrMicrophoneOn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DeviceProgram {
    pub name: &'static str,
    pub purpose: DeviceProgramPurpose,
}

const PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE: &[&str] = &["Voicemod"];

const PROGRAMS_THAT_PASS_A_CAMERA_OR_MICROPHONE_ON: &[&str] =
    &["OBS", "Streamlabs Desktop", "Loopback", "Audio Hijack", "mmhmm Studio", "XSplit VCam", "Elgato Camera Hub"];

pub(crate) fn device_program_named(name: &str) -> Option<DeviceProgram> {
    let wanted = normalized(name);
    let listed_for = |purpose: DeviceProgramPurpose, names: &'static [&'static str]| {
        names.iter().find(|listed| normalized(listed) == wanted).map(|listed| DeviceProgram { name: listed, purpose })
    };
    listed_for(DeviceProgramPurpose::ChangesAFaceOrAVoice, PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE).or_else(|| {
        listed_for(DeviceProgramPurpose::PassesACameraOrMicrophoneOn, PROGRAMS_THAT_PASS_A_CAMERA_OR_MICROPHONE_ON)
    })
}

pub(crate) fn service_for_destination(destination: &str) -> Option<Service> {
    let destination = destination.to_lowercase();
    let destination = destination.strip_suffix('.').unwrap_or(&destination);
    LISTINGS
        .iter()
        .filter(|listing| listing.matches(destination))
        .max_by_key(|listing| listing.specificity())
        .map(|listing| listing.service)
}

impl Listing {
    fn specificity(&self) -> usize {
        self.name.len()
    }

    fn matches(&self, destination: &str) -> bool {
        destination == self.name
            || (self.covers == Covers::WholeDomain
                && destination.strip_suffix(self.name).is_some_and(|rest| rest.ends_with('.')))
    }
}

pub(crate) fn is_known_assistant(app_name: &str) -> bool {
    NORMALIZED_INTERVIEW_ASSISTANT_NAMES.contains(&normalized(app_name).as_str())
}

pub(crate) fn service_of_ai_tool_named(app_name: &str) -> Option<&'static str> {
    let name = normalized(app_name);
    NORMALIZED_NAMES_OF_AI_TOOLS_AND_THE_SERVICE_OF_EACH
        .iter()
        .find(|(tool, _)| *tool == name)
        .map(|(_, service)| *service)
}

pub(crate) fn is_local_model_runtime(app_name: &str) -> bool {
    NORMALIZED_LOCAL_MODEL_RUNTIME_NAMES.contains(&normalized(app_name).as_str())
}

pub(crate) fn is_bare_address(destination: &str) -> bool {
    is_ipv4_address(destination) || is_ipv6_address(destination)
}

fn is_ipv4_address(destination: &str) -> bool {
    let parts: Vec<&str> = destination.split('.').collect();
    parts.len() == 4 && parts.iter().all(|part| part.parse::<u8>().is_ok())
}

fn is_ipv6_address(destination: &str) -> bool {
    let without_zone = destination.split('%').next().unwrap_or(destination);
    without_zone.contains(':')
        && without_zone.chars().all(|character| character.is_ascii_hexdigit() || matches!(character, ':' | '.'))
}

fn normalized(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|character| !character.is_whitespace() && !matches!(character, '-' | '_' | '.'))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name_of(destination: &str) -> Option<&'static str> {
        service_for_destination(destination).map(|service| service.name)
    }

    #[test]
    fn a_listing_for_one_name_matches_that_name_only() {
        assert_eq!(name_of("api.openai.com"), Some("OpenAI"));
        assert_eq!(name_of("status.openai.com"), None, "the vendor's other sites are not the service");
        assert_eq!(name_of("docs.anthropic.com"), None);
        assert_eq!(name_of("eu.api.openai.com"), None, "a listing for one name does not cover names under it");
    }

    #[test]
    fn a_listed_domain_matches_itself_and_every_name_under_it() {
        assert_eq!(name_of("claude.ai"), Some("Anthropic"));
        assert_eq!(name_of("api.githubcopilot.com"), Some("GitHub Copilot"));
        assert_eq!(name_of("myorg.openai.azure.com"), Some("Azure OpenAI"));
    }

    #[test]
    fn a_name_that_only_ends_with_a_listed_one_does_not_match() {
        assert_eq!(name_of("notclaude.ai"), None);
        assert_eq!(name_of("claude.ai.example.org"), None);
        assert_eq!(name_of("example.org"), None);
        assert_eq!(name_of(""), None);
        assert_eq!(name_of("."), None);
    }

    #[test]
    fn case_and_a_trailing_dot_are_ignored() {
        assert_eq!(name_of("CHATGPT.COM."), Some("OpenAI"));
    }

    #[test]
    fn every_name_on_the_name_lists_is_already_normalized() {
        for name in NORMALIZED_INTERVIEW_ASSISTANT_NAMES.iter().chain(NORMALIZED_LOCAL_MODEL_RUNTIME_NAMES) {
            assert_eq!(normalized(name), *name);
        }
    }

    #[test]
    fn every_listing_is_lower_case_and_listed_once() {
        for (place, listing) in LISTINGS.iter().enumerate() {
            assert_eq!(listing.name, listing.name.to_lowercase());
            assert!(
                !LISTINGS[..place].iter().any(|earlier| earlier.name == listing.name),
                "{} is listed twice",
                listing.name
            );
        }
    }

    #[test]
    fn the_shared_list_of_service_names_is_every_listed_service_once_in_the_order_listed() {
        let shared: Vec<String> =
            serde_json::from_str(include_str!("../../../fixtures/formats/listed-ai-services.json")).unwrap();
        let mut listed: Vec<&str> = Vec::new();
        for listing in LISTINGS {
            if !listed.contains(&listing.service.name) {
                listed.push(listing.service.name);
            }
        }
        assert_eq!(shared, listed);
    }

    #[test]
    fn the_kind_of_service_is_kept() {
        assert_eq!(service_for_destination("api.deepgram.com").map(|service| service.kind), Some(SpeechToText));
        assert_eq!(service_for_destination("www.cluely.com").map(|service| service.kind), Some(InterviewAssistant));
        assert_eq!(service_for_destination("api2.cursor.sh").map(|service| service.kind), Some(CodingAssistant));
    }

    #[test]
    fn an_assistant_is_recognised_by_its_whole_name_whatever_the_separators() {
        assert!(is_known_assistant("Cluely"));
        assert!(is_known_assistant("Interview Coder"));
        assert!(is_known_assistant("interview-coder"));
        assert!(!is_known_assistant("Semifinal Rounds"));
        assert!(!is_known_assistant("Cluely Detector"));
        assert!(!is_known_assistant("Notes"));
    }

    #[test]
    fn an_ai_tool_is_recognised_by_its_whole_name_and_names_its_service() {
        assert_eq!(service_of_ai_tool_named("Claude"), Some("Anthropic"));
        assert_eq!(service_of_ai_tool_named("claude"), Some("Anthropic"));
        assert_eq!(service_of_ai_tool_named("ChatGPT"), Some("OpenAI"));
        assert_eq!(service_of_ai_tool_named("Le Chat"), Some("Mistral"));
        assert_eq!(service_of_ai_tool_named("Cursor"), Some("Cursor"));
        assert_eq!(service_of_ai_tool_named("Cursor Blinker"), None);
        assert_eq!(service_of_ai_tool_named("Claudette"), None);
        assert_eq!(service_of_ai_tool_named("Editor"), None);
    }

    #[test]
    fn every_ai_tool_known_by_name_is_of_a_listed_service() {
        for (tool, service) in NORMALIZED_NAMES_OF_AI_TOOLS_AND_THE_SERVICE_OF_EACH {
            assert_eq!(*tool, normalized(tool), "{tool} is written as it is compared");
            assert!(LISTINGS.iter().any(|listing| listing.service.name == *service), "{service} is not listed");
        }
    }

    #[test]
    fn a_program_made_to_change_a_face_or_a_voice_is_recognised_by_its_whole_name_and_stated_as_that() {
        let voicemod = device_program_named("voicemod").unwrap();
        assert_eq!((voicemod.name, voicemod.purpose), ("Voicemod", DeviceProgramPurpose::ChangesAFaceOrAVoice));
        assert_eq!(device_program_named("Voicemod Helper"), None);
        assert_eq!(device_program_named("Voice Memos"), None);
    }

    #[test]
    fn a_program_that_passes_a_camera_or_microphone_on_is_stated_as_that_and_never_as_one_that_changes_a_face() {
        for name in PROGRAMS_THAT_PASS_A_CAMERA_OR_MICROPHONE_ON {
            let program = device_program_named(name).unwrap();
            assert_eq!((program.name, program.purpose), (*name, DeviceProgramPurpose::PassesACameraOrMicrophoneOn));
        }
        assert_eq!(device_program_named("obs").map(|program| program.name), Some("OBS"));
        assert_eq!(device_program_named("audio-hijack").map(|program| program.name), Some("Audio Hijack"));
        assert_eq!(device_program_named("OBS Virtual Camera"), None);
        assert_eq!(device_program_named("Jobs"), None);
    }

    #[test]
    fn no_program_is_on_both_lists_of_device_programs_and_none_is_listed_twice() {
        let every: Vec<String> = PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE
            .iter()
            .chain(PROGRAMS_THAT_PASS_A_CAMERA_OR_MICROPHONE_ON)
            .map(|name| normalized(name))
            .collect();
        for (place, name) in every.iter().enumerate() {
            assert!(!every[..place].contains(name), "{name} is listed twice");
        }
        assert_eq!(PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE, ["Voicemod"]);
    }

    #[test]
    fn a_local_runtime_is_recognised_by_its_whole_name() {
        assert!(is_local_model_runtime("ollama"));
        assert!(is_local_model_runtime("LM Studio"));
        assert!(is_local_model_runtime("llama-server"));
        assert!(!is_local_model_runtime("Realm Studio"));
        assert!(!is_local_model_runtime("Follamac"));
        assert!(!is_local_model_runtime("Safari"));
    }

    #[test]
    fn tells_addresses_from_names() {
        assert!(is_bare_address("203.0.113.9"));
        assert!(is_bare_address("2001:db8::1"));
        assert!(is_bare_address("fe80::1%en0"));
        assert!(!is_bare_address("api.openai.com"));
        assert!(!is_bare_address("1.2.3"));
        assert!(!is_bare_address("1.2.3.999"));
        assert!(!is_bare_address("1..3.4"));
        assert!(!is_bare_address(""));
    }
}
