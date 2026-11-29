// SPDX-License-Identifier: AGPL-3.0-only
use std::ffi::c_void;

use sapiens_ports::driven::{ObservedWindow, Pid};
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetLayeredWindowAttributes, GetShellWindow, GetSystemMetrics, GetWindowDisplayAffinity,
    GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, LWA_ALPHA,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SYSTEM_METRICS_INDEX, WS_EX_LAYERED,
    WS_EX_TOPMOST,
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
    shell_window().is_some_and(|shell| affinity_of(shell).is_some())
}

pub(super) fn thread_and_pid_of(window: HWND) -> (u32, u32) {
    let mut pid = 0u32;
    // SAFETY: the pid is written to a value that lives until the call returns; a window that is gone answers zero.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&raw mut pid)) };
    (thread, pid)
}

pub(super) fn system_metric(metric: SYSTEM_METRICS_INDEX) -> i32 {
    // SAFETY: the call takes a number by value and answers with one.
    unsafe { GetSystemMetrics(metric) }
}

fn shell_window() -> Option<HWND> {
    // SAFETY: the call takes nothing and answers with a handle, which may be empty.
    let shell = unsafe { GetShellWindow() };
    (!shell.is_invalid()).then_some(shell)
}

fn windows_front_to_back() -> Vec<Window> {
    let handles = handles_front_to_back();
    let screen = whole_screen();
    handles.into_iter().filter_map(|handle| read(handle, &screen)).collect()
}

fn handles_front_to_back() -> Vec<HWND> {
    let mut handles: Vec<HWND> = Vec::new();
    // SAFETY: Windows calls `collect` only before this call returns, with the address given here, and the list at
    // that address lives until then and is used by nothing else meanwhile.
    let collected = unsafe { EnumWindows(Some(collect), LPARAM(std::ptr::from_mut(&mut handles) as isize)) };
    if collected.is_ok() {
        handles
    } else {
        Vec::new()
    }
}

unsafe extern "system" fn collect(window: HWND, handles: LPARAM) -> BOOL {
    let handles = handles.0 as *mut Vec<HWND>;
    // SAFETY: the address is the one `handles_front_to_back` gave to the listing, of a list only this call uses.
    if let Some(handles) = unsafe { handles.as_mut() } {
        handles.push(window);
    }
    BOOL::from(true)
}

fn read(window: HWND, screen: &RECT) -> Option<Window> {
    if CLASSES_OF_THE_SURFACES_OF_THE_SHELL.contains(&class_of(window).as_str()) {
        return None;
    }
    let place = place_of(window)?;
    let (width, height) = (f64::from(place.right - place.left), f64::from(place.bottom - place.top));
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let (_, pid) = thread_and_pid_of(window);
    let owner_name = processes::app_of(pid)?;
    let extended_style = extended_style_of(window);
    let is_shown = is_visible_and_not_minimised(window) && !is_cloaked(window);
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

fn place_of(window: HWND) -> Option<RECT> {
    let mut place = RECT::default();
    // SAFETY: the place is written to a value that lives until the call returns; a window that is gone is an error.
    unsafe { GetWindowRect(window, &raw mut place) }.ok().map(|()| place)
}

fn extended_style_of(window: HWND) -> u32 {
    // SAFETY: the call takes a handle and a number by value; a window that is gone answers zero.
    unsafe { GetWindowLongW(window, GWL_EXSTYLE) }.cast_unsigned()
}

fn is_visible_and_not_minimised(window: HWND) -> bool {
    // SAFETY: both calls take a handle by value; a window that is gone answers no.
    unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() }
}

fn class_of(window: HWND) -> String {
    let mut name = [0u16; MOST_UNITS_IN_THE_NAME_OF_A_CLASS];
    // SAFETY: the call is given the slice and writes no further than its length.
    let units = unsafe { GetClassNameW(window, &mut name) };
    text_up_to_its_end(&name[..usize::try_from(units).unwrap_or(0).min(name.len())])
}

fn is_cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: the attribute asked for is four bytes, and the call is given a value of four bytes and that size.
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
    // SAFETY: both answers are written to values that live until the call returns.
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
    // SAFETY: the answer is written to a value that lives until the call returns; a window that is gone is an error.
    unsafe { GetWindowDisplayAffinity(window, &raw mut affinity) }.ok().map(|()| affinity)
}

fn whole_screen() -> RECT {
    let (left, top) = (system_metric(SM_XVIRTUALSCREEN), system_metric(SM_YVIRTUALSCREEN));
    let (width, height) = (system_metric(SM_CXVIRTUALSCREEN), system_metric(SM_CYVIRTUALSCREEN));
    RECT { left, top, right: left + width, bottom: top + height }
}

fn overlaps(place: &RECT, screen: &RECT) -> bool {
    place.left < screen.right && place.right > screen.left && place.top < screen.bottom && place.bottom > screen.top
}
