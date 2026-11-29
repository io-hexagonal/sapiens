// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;

use sapiens_ports::driven::{ObservedWindow, Pid};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetLayeredWindowAttributes, GetShellWindow, GetSystemMetrics, GetWindowDisplayAffinity,
    GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, LWA_ALPHA,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WS_EX_LAYERED, WS_EX_TOPMOST,
};

use super::processes;
use super::text::text_up_to_its_end;

const CLASSES_OF_THE_SURFACES_OF_THE_SHELL: &[&str] =
    &["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "Windows.UI.Core.CoreWindow"];
const MOST_UNITS_IN_THE_NAME_OF_A_CLASS: usize = 256;
const SHOWN_TO_EVERY_CAPTURE: u32 = 0;
const FULLY_OPAQUE: f64 = 255.0;

#[derive(Debug)]
struct Window {
    observed: ObservedWindow,
    is_on_screen: bool,
}

pub(crate) fn on_screen() -> Vec<ObservedWindow> {
    windows_front_to_back().into_iter().filter(|window| window.is_on_screen).map(|window| window.observed).collect()
}

pub(crate) fn off_screen_hidden_from_capture() -> Vec<ObservedWindow> {
    windows_front_to_back()
        .into_iter()
        .filter(|window| !window.is_on_screen && window.observed.is_hidden_from_capture)
        .map(|window| window.observed)
        .collect()
}

pub(crate) fn can_read_whether_a_window_hides_from_capture() -> bool {
    let shell = unsafe { GetShellWindow() };
    !shell.is_invalid() && affinity_of(shell).is_some()
}

fn windows_front_to_back() -> Vec<Window> {
    let mut handles: Vec<HWND> = Vec::new();
    let collected = unsafe { EnumWindows(Some(collect), LPARAM(std::ptr::from_mut(&mut handles) as isize)) };
    if collected.is_err() {
        return Vec::new();
    }
    let screen = whole_screen();
    handles.into_iter().filter_map(|handle| read(handle, &screen)).collect()
}

unsafe extern "system" fn collect(window: HWND, handles: LPARAM) -> BOOL {
    let handles = handles.0 as *mut Vec<HWND>;
    if let Some(handles) = unsafe { handles.as_mut() } {
        handles.push(window);
    }
    BOOL::from(true)
}

fn read(window: HWND, screen: &RECT) -> Option<Window> {
    if CLASSES_OF_THE_SURFACES_OF_THE_SHELL.contains(&class_of(window).as_str()) {
        return None;
    }
    let mut place = RECT::default();
    unsafe { GetWindowRect(window, &raw mut place) }.ok()?;
    let (width, height) = (f64::from(place.right - place.left), f64::from(place.bottom - place.top));
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(window, Some(&raw mut pid)) };
    let owner_name = processes::app_of(pid)?;
    let extended_style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) }.cast_unsigned();
    let is_shown =
        unsafe { IsWindowVisible(window) }.as_bool() && !unsafe { IsIconic(window) }.as_bool() && !is_cloaked(window);
    Some(Window {
        observed: ObservedWindow {
            pid: Pid::from(pid),
            owner_name,
            width,
            height,
            alpha: opacity_of(window, extended_style),
            is_normal_level: extended_style & WS_EX_TOPMOST.0 == 0,
            is_hidden_from_capture: affinity_of(window).is_some_and(|affinity| affinity != SHOWN_TO_EVERY_CAPTURE),
        },
        is_on_screen: is_shown && overlaps(&place, screen),
    })
}

fn class_of(window: HWND) -> String {
    let mut name = [0u16; MOST_UNITS_IN_THE_NAME_OF_A_CLASS];
    let units = unsafe { GetClassNameW(window, &mut name) };
    text_up_to_its_end(&name[..usize::try_from(units).unwrap_or(0).min(name.len())])
}

fn is_cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    let was_read = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED,
            std::ptr::from_mut(&mut cloaked).cast::<c_void>(),
            size_of::<u32>() as u32,
        )
    }
    .is_ok();
    was_read && cloaked != 0
}

fn opacity_of(window: HWND, extended_style: u32) -> f64 {
    if extended_style & WS_EX_LAYERED.0 == 0 {
        return 1.0;
    }
    let mut alpha = 0u8;
    let mut what_was_set = LWA_ALPHA;
    let was_read =
        unsafe { GetLayeredWindowAttributes(window, None, Some(&raw mut alpha), Some(&raw mut what_was_set)) }.is_ok();
    if was_read && what_was_set.contains(LWA_ALPHA) {
        f64::from(alpha) / FULLY_OPAQUE
    } else {
        1.0
    }
}

fn affinity_of(window: HWND) -> Option<u32> {
    let mut affinity = 0u32;
    unsafe { GetWindowDisplayAffinity(window, &raw mut affinity) }.ok().map(|()| affinity)
}

fn whole_screen() -> RECT {
    let (left, top) = unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN)) };
    let (width, height) = unsafe { (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) };
    RECT { left, top, right: left + width, bottom: top + height }
}

fn overlaps(place: &RECT, screen: &RECT) -> bool {
    place.left < screen.right && place.right > screen.left && place.top < screen.bottom && place.bottom > screen.top
}
