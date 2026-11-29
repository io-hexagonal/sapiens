// SPDX-License-Identifier: AGPL-3.0-only
use sapiens_ports::driven::Pid;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO,
};

const MILLISECONDS_WITHOUT_INPUT_BEFORE_IDLE: u32 = 120_000;

pub(crate) fn focused_pid() -> Option<Pid> {
    if milliseconds_since_the_last_input()? >= MILLISECONDS_WITHOUT_INPUT_BEFORE_IDLE {
        return None;
    }
    let in_front = unsafe { GetForegroundWindow() };
    if in_front.is_invalid() {
        return None;
    }
    let mut pid_of_the_window_in_front = 0u32;
    let thread = unsafe { GetWindowThreadProcessId(in_front, Some(&raw mut pid_of_the_window_in_front)) };
    let mut input_of_the_thread = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let window_that_takes_the_keys = unsafe { GetGUIThreadInfo(thread, &raw mut input_of_the_thread) }
        .ok()
        .map(|()| input_of_the_thread.hwndFocus)
        .filter(|window| !window.is_invalid());
    let mut pid = pid_of_the_window_in_front;
    if let Some(window) = window_that_takes_the_keys {
        unsafe { GetWindowThreadProcessId(window, Some(&raw mut pid)) };
    }
    (pid != 0).then(|| Pid::from(pid))
}

fn milliseconds_since_the_last_input() -> Option<u32> {
    let mut last_input = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { GetLastInputInfo(&raw mut last_input) }
        .as_bool()
        .then(|| unsafe { GetTickCount() }.wrapping_sub(last_input.dwTime))
}
