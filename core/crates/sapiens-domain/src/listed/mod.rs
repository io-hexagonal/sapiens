// SPDX-License-Identifier: AGPL-3.0-only
pub(crate) mod ai_tools;
pub(crate) mod face_and_voice_programs;

fn normalized(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|character| !character.is_whitespace() && !matches!(character, '-' | '_' | '.'))
        .collect()
}
