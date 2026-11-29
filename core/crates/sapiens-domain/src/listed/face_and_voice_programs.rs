// SPDX-License-Identifier: AGPL-3.0-only
use super::normalized;

const PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE: &[&str] = &["Voicemod"];

pub(crate) fn is_named_as_a_program_made_to_change_a_face_or_a_voice(app_name: &str) -> bool {
    let name = normalized(app_name);
    PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE.iter().any(|listed| normalized(listed) == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_made_to_change_a_face_or_a_voice_is_recognised_by_its_whole_name() {
        assert!(is_named_as_a_program_made_to_change_a_face_or_a_voice("Voicemod"));
        assert!(is_named_as_a_program_made_to_change_a_face_or_a_voice("voicemod"));
        assert!(!is_named_as_a_program_made_to_change_a_face_or_a_voice("Voicemod Helper"));
        assert!(!is_named_as_a_program_made_to_change_a_face_or_a_voice("Voice Memos"));
        assert!(!is_named_as_a_program_made_to_change_a_face_or_a_voice("OBS"));
    }

    #[test]
    fn the_list_holds_only_the_names_that_were_read_from_a_source() {
        assert_eq!(PROGRAMS_MADE_TO_CHANGE_A_FACE_OR_A_VOICE, ["Voicemod"]);
    }
}
