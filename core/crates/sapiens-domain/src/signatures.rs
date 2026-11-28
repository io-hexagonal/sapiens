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
    HostOnly,
    WholeDomain,
}

struct Listing {
    name: &'static str,
    covers: Covers,
    service: Service,
}

const fn host(name: &'static str, service: &'static str, kind: ServiceKind) -> Listing {
    Listing { name, covers: Covers::HostOnly, service: Service { name: service, kind } }
}

const fn domain(name: &'static str, service: &'static str, kind: ServiceKind) -> Listing {
    Listing { name, covers: Covers::WholeDomain, service: Service { name: service, kind } }
}

use ServiceKind::{CodingAssistant, InterviewAssistant, Model, SpeechToText};

const LISTINGS: &[Listing] = &[
    host("api.openai.com", "OpenAI", Model),
    domain("chatgpt.com", "OpenAI", Model),
    host("chat.openai.com", "OpenAI", Model),
    domain("openai.azure.com", "Azure OpenAI", Model),
    host("api.anthropic.com", "Anthropic", Model),
    domain("claude.ai", "Anthropic", Model),
    host("generativelanguage.googleapis.com", "Google Gemini", Model),
    host("gemini.google.com", "Google Gemini", Model),
    host("aistudio.google.com", "Google Gemini", Model),
    host("copilot.microsoft.com", "Microsoft Copilot", Model),
    host("api.x.ai", "xAI", Model),
    domain("grok.com", "xAI", Model),
    host("api.mistral.ai", "Mistral", Model),
    host("chat.mistral.ai", "Mistral", Model),
    host("api.groq.com", "Groq", Model),
    host("api.perplexity.ai", "Perplexity", Model),
    host("www.perplexity.ai", "Perplexity", Model),
    host("perplexity.ai", "Perplexity", Model),
    host("api.deepseek.com", "DeepSeek", Model),
    host("chat.deepseek.com", "DeepSeek", Model),
    host("api.cohere.com", "Cohere", Model),
    host("api.cohere.ai", "Cohere", Model),
    host("openrouter.ai", "OpenRouter", Model),
    host("api.together.xyz", "Together", Model),
    host("api.together.ai", "Together", Model),
    host("api.fireworks.ai", "Fireworks", Model),
    host("api.cerebras.ai", "Cerebras", Model),
    host("api.replicate.com", "Replicate", Model),
    host("api-inference.huggingface.co", "Hugging Face", Model),
    domain("githubcopilot.com", "GitHub Copilot", CodingAssistant),
    domain("cursor.sh", "Cursor", CodingAssistant),
    host("server.codeium.com", "Codeium", CodingAssistant),
    host("api.deepgram.com", "Deepgram", SpeechToText),
    host("api.assemblyai.com", "AssemblyAI", SpeechToText),
    host("api.gladia.io", "Gladia", SpeechToText),
    host("api.rev.ai", "Rev AI", SpeechToText),
    domain("cluely.com", "Cluely", InterviewAssistant),
    domain("interviewcoder.co", "Interview Coder", InterviewAssistant),
    domain("finalroundai.com", "Final Round AI", InterviewAssistant),
];

const NORMALIZED_INTERVIEW_ASSISTANT_NAMES: &[&str] =
    &["cluely", "interviewcoder", "finalroundai", "lockedinai", "parakeetai"];

const NORMALIZED_LOCAL_MODEL_RUNTIME_NAMES: &[&str] =
    &["ollama", "lmstudio", "llamaserver", "llamacpp", "gpt4all", "koboldcpp"];

pub(crate) fn service_for_host(destination: &str) -> Option<Service> {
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
        service_for_host(destination).map(|service| service.name)
    }

    #[test]
    fn a_listed_host_matches_itself_only() {
        assert_eq!(name_of("api.openai.com"), Some("OpenAI"));
        assert_eq!(name_of("status.openai.com"), None, "the vendor's other sites are not the service");
        assert_eq!(name_of("docs.anthropic.com"), None);
        assert_eq!(name_of("eu.api.openai.com"), None, "a host listing does not cover names under it");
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
    fn the_kind_of_service_is_kept() {
        assert_eq!(service_for_host("api.deepgram.com").map(|service| service.kind), Some(SpeechToText));
        assert_eq!(service_for_host("www.cluely.com").map(|service| service.kind), Some(InterviewAssistant));
        assert_eq!(service_for_host("api2.cursor.sh").map(|service| service.kind), Some(CodingAssistant));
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
