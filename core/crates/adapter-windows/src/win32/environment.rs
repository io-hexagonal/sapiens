// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;

use sapiens_domain::Environment;
use windows::core::{w, PCWSTR};
use windows::Win32::Devices::Display::{
    GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
    DISPLAYCONFIG_TOPOLOGY_CLONE, DISPLAYCONFIG_TOPOLOGY_ID, QDC_DATABASE_CURRENT,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::UI::WindowsAndMessaging::SM_CMONITORS;

use crate::firmware::names_a_virtual_machine;

use super::text::text_up_to_its_end;

const WHAT_THE_FIRMWARE_SAYS_OF_THE_MACHINE: PCWSTR = w!("HARDWARE\\DESCRIPTION\\System\\BIOS");
const MOST_UNITS_IN_A_NAME_FROM_THE_FIRMWARE: usize = 256;

pub(crate) fn facts() -> Environment {
    Environment {
        can_read_keyboard_focus: super::focus::can_be_read(),
        can_read_whether_windows_hide_from_capture: super::windows::can_read_whether_a_window_hides_from_capture(),
        can_read_sound_inputs: false,
        can_read_cameras: false,
        can_count_input: super::input::is_counting(),
        display_count: u32::try_from(super::windows::system_metric(SM_CMONITORS)).unwrap_or(1).max(1),
        is_mirrored: shows_the_same_picture_on_two_displays(),
        is_virtual_machine: names_a_virtual_machine(
            &said_by_the_firmware(w!("SystemManufacturer")),
            &said_by_the_firmware(w!("SystemProductName")),
        ),
    }
}

fn shows_the_same_picture_on_two_displays() -> bool {
    let (mut path_count, mut mode_count) = (0u32, 0u32);
    // SAFETY: both counts are written to values that live until the call returns.
    let were_counted =
        unsafe { GetDisplayConfigBufferSizes(QDC_DATABASE_CURRENT, &raw mut path_count, &raw mut mode_count) }.is_ok();
    if !were_counted {
        return false;
    }
    let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
    let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
    let mut arrangement = DISPLAYCONFIG_TOPOLOGY_ID::default();
    // SAFETY: each list holds as many records as the count given with it, so the call writes inside both.
    let was_read = unsafe {
        QueryDisplayConfig(
            QDC_DATABASE_CURRENT,
            &raw mut path_count,
            paths.as_mut_ptr(),
            &raw mut mode_count,
            modes.as_mut_ptr(),
            Some(&raw mut arrangement),
        )
    }
    .is_ok();
    was_read && arrangement == DISPLAYCONFIG_TOPOLOGY_CLONE
}

fn said_by_the_firmware(name: PCWSTR) -> String {
    let mut value = [0u16; MOST_UNITS_IN_A_NAME_FROM_THE_FIRMWARE];
    let mut bytes = size_of_val(&value) as u32;
    // SAFETY: the call is given the value's size in bytes and writes no further; the names end in a zero.
    let was_read = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            WHAT_THE_FIRMWARE_SAYS_OF_THE_MACHINE,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(value.as_mut_ptr().cast::<c_void>()),
            Some(&raw mut bytes),
        )
    }
    .is_ok();
    if was_read {
        text_up_to_its_end(&value)
    } else {
        String::new()
    }
}
