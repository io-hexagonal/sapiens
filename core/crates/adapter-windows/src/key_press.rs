// SPDX-License-Identifier: AGPL-3.0-only
const VIRTUAL_KEYS_THAT_ONLY_CHANGE_WHAT_OTHER_KEYS_TYPE: &[u16] =
    &[0x10, 0x11, 0x12, 0x14, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5];

pub(crate) fn is_counted_as_a_key(virtual_key: u16, was_pressed: bool) -> bool {
    was_pressed && !VIRTUAL_KEYS_THAT_ONLY_CHANGE_WHAT_OTHER_KEYS_TYPE.contains(&virtual_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_C: u16 = 0x43;
    const KEY_ENTER: u16 = 0x0D;
    const KEY_SPACE: u16 = 0x20;

    #[test]
    fn a_key_that_types_or_acts_counts_when_it_is_pressed_and_not_when_it_is_released() {
        assert!(is_counted_as_a_key(KEY_C, true));
        assert!(is_counted_as_a_key(KEY_ENTER, true));
        assert!(is_counted_as_a_key(KEY_SPACE, true));
        assert!(!is_counted_as_a_key(KEY_C, false));
    }

    #[test]
    fn shift_control_alt_caps_lock_and_the_windows_keys_are_not_counted_as_the_mac_does_not_count_its_modifiers() {
        for modifier in [0x10, 0x11, 0x12, 0x14, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5] {
            assert!(!is_counted_as_a_key(modifier, true), "{modifier:#x}");
        }
    }
}
