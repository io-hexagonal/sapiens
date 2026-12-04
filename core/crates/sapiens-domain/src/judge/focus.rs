// SPDX-License-Identifier: AGPL-3.0-only
use crate::snapshot::SecondSnapshot;

const FEWEST_SECONDS_WITHOUT_INPUT_BEFORE_NO_APP_HAS_FOCUS: u32 = 120;

pub(super) fn app_in_focus(snapshot: &SecondSnapshot) -> Option<&str> {
    let is_anyone_there = snapshot.seconds_since_the_last_input < FEWEST_SECONDS_WITHOUT_INPUT_BEFORE_NO_APP_HAS_FOCUS;
    snapshot.focused_app.as_deref().filter(|_| is_anyone_there)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn focus_on_the_editor_after(seconds_since_the_last_input: u32) -> SecondSnapshot {
        SecondSnapshot {
            focused_app: Some("Editor".into()),
            seconds_since_the_last_input,
            ..SecondSnapshot::quiet_with_the_network_in_view()
        }
    }

    #[test]
    fn an_app_keeps_focus_until_two_minutes_have_passed_without_input() {
        assert_eq!(app_in_focus(&focus_on_the_editor_after(0)), Some("Editor"));
        assert_eq!(app_in_focus(&focus_on_the_editor_after(119)), Some("Editor"));
    }

    #[test]
    fn no_app_has_focus_from_two_minutes_without_input() {
        assert_eq!(app_in_focus(&focus_on_the_editor_after(120)), None);
        assert_eq!(app_in_focus(&focus_on_the_editor_after(u32::MAX)), None);
    }

    #[test]
    fn no_app_has_focus_when_the_host_names_none() {
        assert_eq!(app_in_focus(&SecondSnapshot::quiet_with_the_network_in_view()), None);
    }
}
