// SPDX-License-Identifier: AGPL-3.0-only

//! Where the user's input went, second by second.

use crate::snapshot::SecondSnapshot;

/// What the user's typing and clicking did in one second.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum InputSecond {
    /// No keys or clicks.
    Quiet,
    /// Keys or clicks, received by this app.
    To(String),
    /// Keys or clicks, but the app that received them could not be identified.
    Unattributed,
}

impl InputSecond {
    pub fn of(snapshot: &SecondSnapshot) -> InputSecond {
        if snapshot.input.keys == 0 && snapshot.input.clicks == 0 {
            return InputSecond::Quiet;
        }
        match snapshot.focused_app.as_deref() {
            Some(app) if !app.is_empty() => InputSecond::To(app.to_string()),
            _ => InputSecond::Unattributed,
        }
    }

    pub fn is_quiet(&self) -> bool {
        *self == InputSecond::Quiet
    }

    /// Input that is known to have gone to some app other than `app`.
    pub fn went_elsewhere_than(&self, app: &str) -> bool {
        matches!(self, InputSecond::To(receiver) if receiver != app)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::InputCounts;

    fn second(keys: u32, clicks: u32, focused: Option<&str>) -> InputSecond {
        InputSecond::of(&SecondSnapshot {
            input: InputCounts { keys, clicks, scrolls: 9 },
            focused_app: focused.map(String::from),
            ..SecondSnapshot::default()
        })
    }

    #[test]
    fn scrolling_alone_is_not_input_to_react_to() {
        assert!(second(0, 0, Some("Editor")).is_quiet());
    }

    #[test]
    fn keys_or_clicks_go_to_the_focused_app() {
        assert_eq!(second(1, 0, Some("Editor")), InputSecond::To("Editor".into()));
        assert_eq!(second(0, 1, Some("Editor")), InputSecond::To("Editor".into()));
        assert_eq!(second(u32::MAX, u32::MAX, Some("Editor")), InputSecond::To("Editor".into()));
    }

    #[test]
    fn input_with_no_known_receiver_is_unattributed() {
        assert_eq!(second(3, 0, None), InputSecond::Unattributed);
        assert_eq!(second(3, 0, Some("")), InputSecond::Unattributed);
    }

    #[test]
    fn only_input_known_to_be_for_another_app_went_elsewhere() {
        assert!(InputSecond::To("Editor".into()).went_elsewhere_than("Helper"));
        assert!(!InputSecond::To("Helper".into()).went_elsewhere_than("Helper"));
        assert!(!InputSecond::Unattributed.went_elsewhere_than("Helper"));
        assert!(!InputSecond::Quiet.went_elsewhere_than("Helper"));
    }
}
