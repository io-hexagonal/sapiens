// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::Focus;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetGUIThreadInfo, GUITHREADINFO};

use super::processes;
use super::windows::{pid_of_the_app_shown_in, thread_and_pid_of};

const MILLISECONDS_IN_A_SECOND: u32 = 1000;

pub(crate) fn can_be_read() -> bool {
    milliseconds_since_the_last_input().is_some()
}

pub(crate) fn focus() -> Focus {
    let Some(milliseconds) = milliseconds_since_the_last_input() else { return Focus::default() };
    Focus {
        app: focused_pid().and_then(processes::app_of),
        seconds_since_the_last_input: milliseconds / MILLISECONDS_IN_A_SECOND,
    }
}

fn focused_pid() -> Option<u32> {
    let in_front = window_in_front()?;
    let (thread, _) = thread_and_pid_of(in_front);
    let pid = window_that_takes_the_keys_in(thread)
        .map(pid_of_the_app_shown_in)
        .filter(|pid| *pid != 0)
        .unwrap_or_else(|| pid_of_the_app_shown_in(in_front));
    (pid != 0).then_some(pid)
}

fn window_in_front() -> Option<HWND> {
    // SAFETY: the call takes nothing and answers with a handle, which may be empty.
    let in_front = unsafe { GetForegroundWindow() };
    (!in_front.is_invalid()).then_some(in_front)
}

fn window_that_takes_the_keys_in(thread: u32) -> Option<HWND> {
    let mut input_of_the_thread = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    // SAFETY: the record states its own size and lives until the call returns; a thread that is gone is an error.
    unsafe { GetGUIThreadInfo(thread, &raw mut input_of_the_thread) }
        .ok()
        .map(|()| input_of_the_thread.hwndFocus)
        .filter(|window| !window.is_invalid())
}

fn milliseconds_since_the_last_input() -> Option<u32> {
    let mut last_input = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY: the record states its own size and lives until the call returns.
    let was_read = unsafe { GetLastInputInfo(&raw mut last_input) }.as_bool();
    was_read.then(|| milliseconds_since_the_machine_started().wrapping_sub(last_input.dwTime))
}

fn milliseconds_since_the_machine_started() -> u32 {
    // SAFETY: the call takes nothing and reads a counter.
    unsafe { GetTickCount() }
}
