// SPDX-License-Identifier: AGPL-3.0-only

//! What this machine or this session keeps out of view.

use crate::snapshot::SessionContext;

/// A quiet result means little when one of these applies, so they are shown next to the verdicts.
pub(super) fn for_session(context: &SessionContext, is_network_visible: bool) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if !is_network_visible {
        notes.push("Blind spot: connections cannot be observed right now, so AI services cannot be seen.".into());
    }
    if !context.can_read_keyboard_focus {
        notes.push(
            "Blind spot: permission to read keyboard focus is missing, so focus moving to a panel or overlay goes \
             unseen."
                .into(),
        );
    }
    if context.display_count > 1 {
        notes.push(format!(
            "{} displays are connected: a display that is not shared can show anything.",
            context.display_count
        ));
    }
    if context.is_mirrored {
        notes.push("The main display is being mirrored to another screen or device.".into());
    }
    if context.is_virtual_machine {
        notes.push("This is a virtual machine: programs on the host computer are out of view.".into());
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_noted_when_everything_is_in_view() {
        assert_eq!(for_session(&SessionContext::default(), true), Vec::<String>::new());
    }

    #[test]
    fn each_blind_spot_gets_its_own_note() {
        let one = |context: SessionContext, is_network_visible: bool| {
            let notes = for_session(&context, is_network_visible);
            assert_eq!(notes.len(), 1, "{notes:?}");
            notes[0].clone()
        };
        let base = SessionContext::default;
        assert!(one(base(), false).contains("connections cannot be observed"));
        assert!(one(SessionContext { can_read_keyboard_focus: false, ..base() }, true).contains("keyboard focus"));
        assert!(one(SessionContext { display_count: 2, ..base() }, true).starts_with("2 displays are connected"));
        assert!(one(SessionContext { is_mirrored: true, ..base() }, true).contains("mirrored"));
        assert!(one(SessionContext { is_virtual_machine: true, ..base() }, true).contains("virtual machine"));
    }

    #[test]
    fn a_single_display_or_none_reported_is_not_a_blind_spot() {
        assert_eq!(for_session(&SessionContext { display_count: 0, ..SessionContext::default() }, true).len(), 0);
    }
}
