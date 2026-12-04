// SPDX-License-Identifier: AGPL-3.0-only
use std::collections::HashMap;
use std::ffi::c_void;

use sapiens_domain::WindowFact;
use sapiens_ports::driven::WindowsThisSecond;
use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, GetClassNameW, GetLayeredWindowAttributes, GetShellWindow, GetSystemMetrics,
    GetWindowDisplayAffinity, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    GWL_EXSTYLE, LWA_ALPHA, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SYSTEM_METRICS_INDEX, WS_EX_LAYERED, WS_EX_TOPMOST,
};

use crate::window_reading::{
    is_a_surface_of_the_shell, is_the_frame_around_an_app_from_the_store, pid_of_the_app_shown, place_to_measure,
    Place, WindowAsWindowsDescribesIt, CLASS_OF_THE_WINDOW_OF_AN_APP_FROM_THE_STORE,
};

use super::processes;
use super::text::{text_up_to_its_end, wide};

const MOST_UNITS_IN_THE_NAME_OF_A_CLASS: usize = 256;

#[derive(Debug)]
struct Window {
    observed: WindowFact,
    is_on_screen: bool,
}

#[derive(Debug)]
struct ReadingInPhysicalPixels {
    awareness_before: DPI_AWARENESS_CONTEXT,
}

impl ReadingInPhysicalPixels {
    fn begin() -> Option<Self> {
        // SAFETY: the call takes a value and answers with the awareness the thread had, or with nothing when it
        // could not change it.
        let awareness_before = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        (!awareness_before.0.is_null()).then_some(ReadingInPhysicalPixels { awareness_before })
    }
}

impl Drop for ReadingInPhysicalPixels {
    fn drop(&mut self) {
        // SAFETY: the call takes a value, the awareness this thread had before, and answers with one.
        let _ = unsafe { SetThreadDpiAwarenessContext(self.awareness_before) };
    }
}

pub(crate) fn this_second() -> WindowsThisSecond {
    let reading_in_physical_pixels = ReadingInPhysicalPixels::begin();
    let (on_screen, off_screen): (Vec<Window>, Vec<Window>) =
        windows_front_to_back(reading_in_physical_pixels.is_some()).into_iter().partition(|window| window.is_on_screen);
    drop(reading_in_physical_pixels);
    WindowsThisSecond {
        on_screen_front_to_back: on_screen.into_iter().map(|window| window.observed).collect(),
        apps_of_off_screen_windows_hidden_from_capture: off_screen
            .into_iter()
            .filter(|window| window.observed.is_hidden_from_capture)
            .map(|window| window.observed.app)
            .collect(),
    }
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

pub(super) fn pid_of_the_app_shown_in(window: HWND) -> u32 {
    pid_of_the_app_shown_in_a_window_of_class(window, &class_of(window))
}

pub(super) fn pid_of_the_shell() -> Option<u32> {
    shell_window().map(|shell| thread_and_pid_of(shell).1).filter(|pid| *pid != 0)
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

fn windows_front_to_back(is_read_in_physical_pixels: bool) -> Vec<Window> {
    let handles = handles_front_to_back();
    let screen = whole_screen();
    let mut app_of_pid: HashMap<u32, Option<String>> = HashMap::new();
    handles
        .into_iter()
        .filter_map(|handle| read(handle, &screen, is_read_in_physical_pixels, &mut app_of_pid))
        .collect()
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

fn read(
    window: HWND,
    screen: &Place,
    is_read_in_physical_pixels: bool,
    app_of_pid: &mut HashMap<u32, Option<String>>,
) -> Option<Window> {
    let class = class_of(window);
    if is_a_surface_of_the_shell(&class) {
        return None;
    }
    let extended_style = extended_style_of(window);
    let described = WindowAsWindowsDescribesIt {
        place: place_to_measure(is_read_in_physical_pixels, || visible_frame_of(window), || place_of(window))?,
        dots_per_inch: dots_per_inch_of_the_display_of(window),
        is_visible: is_visible(window),
        is_minimised: is_minimised(window),
        is_cloaked: is_cloaked(window),
        is_always_on_top: extended_style & WS_EX_TOPMOST.0 != 0,
        opacity_out_of_255: opacity_of(window, extended_style),
        display_affinity: affinity_of(window),
    };
    let (width, height) = described.size_in_points()?;
    let pid = pid_of_the_app_shown_in_a_window_of_class(window, &class);
    let app = app_of_pid.entry(pid).or_insert_with(|| processes::app_of(pid)).clone()?;
    Some(Window {
        observed: WindowFact {
            app,
            width,
            height,
            alpha: described.alpha(),
            is_normal_level: described.is_normal_level(),
            is_hidden_from_capture: described.is_hidden_from_capture(),
        },
        is_on_screen: described.is_on_screen(screen),
    })
}

fn pid_of_the_app_shown_in_a_window_of_class(window: HWND, class: &str) -> u32 {
    let (_, pid_of_the_window) = thread_and_pid_of(window);
    let pid_of_the_app_inside_its_frame = is_the_frame_around_an_app_from_the_store(class)
        .then(|| window_of_the_app_inside(window))
        .flatten()
        .map(|inside| thread_and_pid_of(inside).1);
    pid_of_the_app_shown(pid_of_the_window, pid_of_the_app_inside_its_frame)
}

fn window_of_the_app_inside(frame: HWND) -> Option<HWND> {
    let class = wide(CLASS_OF_THE_WINDOW_OF_AN_APP_FROM_THE_STORE);
    // SAFETY: the class ends in a zero, as `wide` wrote it, and lives until the call returns; a frame that is gone
    // is an error.
    unsafe { FindWindowExW(Some(frame), None, PCWSTR(class.as_ptr()), PCWSTR::null()) }.ok()
}

fn dots_per_inch_of_the_display_of(window: HWND) -> Option<u32> {
    let (mut across, mut down) = (0u32, 0u32);
    // SAFETY: the first call takes two values and answers with the handle of a display, the nearest one when the
    // window is on none; the second writes both numbers to values that live until it returns.
    unsafe {
        let display = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(display, MDT_EFFECTIVE_DPI, &raw mut across, &raw mut down)
    }
    .ok()
    .map(|()| across)
}

fn place_of(window: HWND) -> Option<Place> {
    let mut place = RECT::default();
    // SAFETY: the place is written to a value that lives until the call returns; a window that is gone is an error.
    unsafe { GetWindowRect(window, &raw mut place) }.ok().map(|()| Place {
        left: place.left,
        top: place.top,
        right: place.right,
        bottom: place.bottom,
    })
}

fn visible_frame_of(window: HWND) -> Option<Place> {
    let mut frame = RECT::default();
    // SAFETY: the attribute asked for is a rectangle, and the call is given a rectangle and its size.
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            std::ptr::from_mut(&mut frame).cast::<c_void>(),
            size_of::<RECT>() as u32,
        )
    }
    .ok()
    .map(|()| Place { left: frame.left, top: frame.top, right: frame.right, bottom: frame.bottom })
}

fn extended_style_of(window: HWND) -> u32 {
    // SAFETY: the call takes a handle and a number by value; a window that is gone answers zero.
    unsafe { GetWindowLongW(window, GWL_EXSTYLE) }.cast_unsigned()
}

fn is_visible(window: HWND) -> bool {
    // SAFETY: the call takes a handle by value; a window that is gone answers no.
    unsafe { IsWindowVisible(window) }.as_bool()
}

fn is_minimised(window: HWND) -> bool {
    // SAFETY: the call takes a handle by value; a window that is gone answers no.
    unsafe { IsIconic(window) }.as_bool()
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

fn opacity_of(window: HWND, extended_style: u32) -> Option<u8> {
    if extended_style & WS_EX_LAYERED.0 == 0 {
        return None;
    }
    let mut alpha = 0u8;
    let mut what_was_set = LWA_ALPHA;
    // SAFETY: both answers are written to values that live until the call returns.
    let was_read =
        unsafe { GetLayeredWindowAttributes(window, None, Some(&raw mut alpha), Some(&raw mut what_was_set)) }.is_ok();
    (was_read && what_was_set.contains(LWA_ALPHA)).then_some(alpha)
}

fn affinity_of(window: HWND) -> Option<u32> {
    let mut affinity = 0u32;
    // SAFETY: the answer is written to a value that lives until the call returns; a window that is gone is an error.
    unsafe { GetWindowDisplayAffinity(window, &raw mut affinity) }.ok().map(|()| affinity)
}

fn whole_screen() -> Place {
    let (left, top) = (system_metric(SM_XVIRTUALSCREEN), system_metric(SM_YVIRTUALSCREEN));
    let (width, height) = (system_metric(SM_CXVIRTUALSCREEN), system_metric(SM_CYVIRTUALSCREEN));
    Place { left, top, right: left.saturating_add(width), bottom: top.saturating_add(height) }
}
